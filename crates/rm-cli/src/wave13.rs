//! Wave 13 CLI surfaces: `rustmotion rig` inspect, validate,
//! evaluate, pose, retarget, template, build, export/import,
//! weights, and LBS-vs-DQ skinning comparison.
//! JSON-per-line output; exit 2 validation, 4 I/O.

use std::path::PathBuf;

use clap::Subcommand;
use rm_character::rigging::SkinOptions;
use rm_character::Model;
use rm_core::rig::{self, Rig};
use rm_core::Project;

use crate::{load_project, log_event, project_dir, CliError};

#[derive(Subcommand)]
pub enum RigCommand {
    /// Rig summary + bones (roles/bind/world/limits), profile
    /// report, health, debug overlay. --from-asset derives
    /// the rig from the character GLB.
    Inspect {
        project: PathBuf,
        #[arg(long)]
        rig: Option<String>,
        #[arg(long)]
        character: Option<String>,
        #[arg(long)]
        from_asset: bool,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Validate rigs + health reports incl. skin weights.
    Validate {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Evaluate a rig at a frame: bone positions, IK errors,
    /// facial values, sockets, pose hash.
    Evaluate {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        rig: Option<String>,
        #[arg(long)]
        character: Option<String>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Pose library: list poses/blends, blend two poses, or
    /// emit a pose thumbnail SVG summary.
    Pose {
        project: PathBuf,
        #[arg(long)]
        rig: Option<String>,
        #[arg(long)]
        blend_a: Option<String>,
        #[arg(long)]
        blend_b: Option<String>,
        #[arg(long, default_value_t = 0.5)]
        t: f32,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Retarget a character clip to a template rig with
    /// proportion scaling; mapping report.
    Retarget {
        project: PathBuf,
        #[arg(long, default_value = "Walk")]
        clip: String,
        #[arg(long, default_value_t = 30)]
        frames: u64,
        #[arg(long, default_value = "quadruped")]
        target_template: String,
        #[arg(long, default_value_t = 1.2)]
        size: f32,
        #[arg(long)]
        in_place: bool,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Print a rig template (humanoid|quadruped|prop) as
    /// normalized rig export JSON.
    Template {
        #[arg(long, default_value = "humanoid")]
        template: String,
        #[arg(long, default_value_t = 1.7)]
        size: f32,
    },
    /// Build a rig from a builder-graph JSON file.
    Build {
        graph: PathBuf,
        #[arg(long, default_value = "built-rig")]
        rig: String,
    },
    /// Export a project rig as normalized JSON.
    Export {
        project: PathBuf,
        #[arg(long)]
        rig: Option<String>,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Import rig export JSON into a project (rewrites RON).
    Import {
        project: PathBuf,
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        character: Option<String>,
    },
    /// Skin-weight validation/prune report + weight-set summary.
    Weights {
        project: PathBuf,
        #[arg(long)]
        bone: Option<String>,
        #[arg(long, default_value_t = 4)]
        max_influences: u32,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Compare LBS vs dual-quaternion skinning on a model
    /// clip frame (vertex delta statistics).
    CompareSkin {
        model: PathBuf,
        #[arg(long, default_value = "Walk")]
        clip: String,
        #[arg(long, default_value_t = 0.5)]
        time: f32,
    },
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

fn find_rig<'a>(
    project: &'a Project,
    rig_id: Option<&str>,
    character: Option<&str>,
) -> Result<&'a Rig, CliError> {
    project
        .rigs
        .iter()
        .find(|rig| {
            rig_id.map(|id| rig.id == id).unwrap_or(false)
                || character
                    .map(|c| rig.character.as_deref() == Some(c))
                    .unwrap_or(false)
        })
        .or_else(|| project.rigs.first())
        .ok_or_else(|| CliError::validation("project has no rigs".to_string()))
}

fn load_model(
    project: &Project,
    file: &std::path::Path,
    character_id: &str,
) -> Result<Model, CliError> {
    let character = project
        .characters
        .iter()
        .find(|c| c.id == character_id)
        .ok_or_else(|| CliError::validation(format!("unknown character '{character_id}'")))?;
    Model::load(&project_dir(file).join(&character.asset))
        .map_err(|e| CliError::validation(format!("cannot load character asset: {e}")))
}

fn template_rig(template: &str, size: f32) -> Result<Rig, CliError> {
    match template {
        "humanoid" | "biped" => Ok(rig::humanoid_template(size)),
        "quadruped" => Ok(rig::quadruped_template(size)),
        "prop" => Ok(rig::prop_template()),
        other => Err(CliError::validation(format!(
            "unknown rig template '{other}'"
        ))),
    }
}

pub fn cmd_rig(command: RigCommand) -> Result<(), CliError> {
    match command {
        RigCommand::Template { template, size } => {
            let rig = template_rig(&template, size)?;
            log_event(rig::export_rig_json(&rig));
            Ok(())
        }
        RigCommand::Build { graph, rig: rig_id } => {
            let text = std::fs::read_to_string(&graph).map_err(|e| CliError::io(e.to_string()))?;
            let graph: rig::RigBuilderGraph = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid builder graph: {e}")))?;
            let rig = rig::build_rig(&graph, &rig_id).map_err(CliError::validation)?;
            log_event(serde_json::json!({
                "event": "rig.build",
                "rig": rig.id,
                "bones": rig.bones.len(),
                "sockets": rig.sockets.len(),
                "ik_chains": rig.ik_chains.len(),
                "profile": rig::profile_report(&rig, &rig.profile),
            }));
            Ok(())
        }
        RigCommand::CompareSkin { model, clip, time } => {
            let model = Model::load(&model).map_err(|e| CliError::validation(e.to_string()))?;
            let clip_ref = model.clip(&clip).ok_or_else(|| {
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
            let pose = model.sample_clip(clip_ref, time);
            let lbs = model.skin(&pose);
            let dq = model.skin_with(
                &pose,
                &SkinOptions {
                    mode: rig::SkinningMode::DualQuaternion,
                    ..SkinOptions::default()
                },
            );
            let mut max_delta = 0.0f32;
            let mut sum_delta = 0.0f32;
            let mut count = 0usize;
            for (a, b) in lbs.iter().zip(dq.iter()) {
                for (va, vb) in a.vertices.iter().zip(b.vertices.iter()) {
                    let delta = rig::v_len(rig::v_sub(va.position, vb.position));
                    max_delta = max_delta.max(delta);
                    sum_delta += delta;
                    count += 1;
                }
            }
            log_event(serde_json::json!({
                "event": "rig.compare_skin",
                "clip": clip,
                "time": time,
                "vertices": count,
                "max_delta": max_delta,
                "mean_delta": if count > 0 { sum_delta / count as f32 } else { 0.0 },
            }));
            Ok(())
        }
        RigCommand::Inspect {
            project,
            rig: rig_id,
            character,
            from_asset,
            scene,
        } => {
            let (project, file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let rig = if from_asset || view.rigs.is_empty() {
                let character_id = character
                    .clone()
                    .or_else(|| view.characters.first().map(|c| c.id.clone()))
                    .ok_or_else(|| CliError::validation("no character to inspect".to_string()))?;
                let model = load_model(&view, &file, &character_id)?;
                model.to_rig(&format!("{character_id}-rig"), Some(&character_id))
            } else {
                find_rig(&view, rig_id.as_deref(), character.as_deref())?.clone()
            };
            let profile = if rig.profile.is_empty() {
                "humanoid"
            } else {
                &rig.profile
            };
            let worlds = rig.rest_world();
            log_event(serde_json::json!({
                "event": "rig.inspect",
                "rig": rig.id,
                "character": rig.character,
                "profile": rig::profile_report(&rig, profile),
                "health": rig::rig_health(&rig, None, profile),
                "bones": rig.bones.iter().map(|bone| {
                    let world = worlds.iter().find(|w| w.id == bone.id);
                    serde_json::json!({
                        "id": bone.id,
                        "name": bone.name,
                        "parent": bone.parent,
                        "role": bone.role,
                        "length": bone.length,
                        "bind_translation": bone.bind_translation,
                        "world_position": world.map(|w| w.position),
                        "depth": world.map(|w| w.depth),
                        "limits": bone.limits,
                    })
                }).collect::<Vec<_>>(),
                "ik_chains": rig.ik_chains,
                "sockets": rig.sockets,
                "poses": rig.poses.iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
            }));
            Ok(())
        }
        RigCommand::Validate { project, scene } => {
            let (project, file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let mut reports = Vec::new();
            for rig in &view.rigs {
                let profile = if rig.profile.is_empty() {
                    "humanoid"
                } else {
                    &rig.profile
                };
                let weights = match &rig.character {
                    Some(character_id) => load_model(&view, &file, character_id)
                        .ok()
                        .map(|model| model.vertex_influences()),
                    None => None,
                };
                reports.push(rig::rig_health(rig, weights.as_deref(), profile));
            }
            let problems = view.validate_rigs();
            log_event(serde_json::json!({
                "event": "rig.validate",
                "valid": problems.is_empty(),
                "problems": problems,
                "reports": reports,
            }));
            if problems.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(
                    "rig validation failed (see problems)".to_string(),
                ))
            }
        }
        RigCommand::Evaluate {
            project,
            frame,
            rig: rig_id,
            character,
            scene,
        } => {
            let (project, file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let rig = find_rig(&view, rig_id.as_deref(), character.as_deref())?.clone();
            let character_id = rig
                .character
                .clone()
                .ok_or_else(|| CliError::validation("rig not bound to a character".to_string()))?;
            let model = load_model(&view, &file, &character_id)?;
            let root_motion = view
                .characters
                .iter()
                .find(|c| c.id == character_id)
                .map(|c| c.root_motion)
                .unwrap_or(false);
            let base_pose_at = |at_frame: u64| {
                let plan = view.pose_plan(&character_id, at_frame);
                if plan.state.is_some() || !plan.additive_joints.is_empty() {
                    model.evaluate_pose_plan(&plan, root_motion)
                } else {
                    let actions: Vec<_> = view
                        .actions
                        .iter()
                        .filter(|a| a.character == character_id)
                        .cloned()
                        .collect();
                    model.evaluate_actions(&actions, at_frame, view.fps, root_motion)
                }
            };
            let (_, evaluation) = model.apply_rig(&rig, frame, view.fps, &base_pose_at);
            log_event(serde_json::json!({
                "event": "rig.evaluate",
                "frame": frame,
                "rig": rig.id,
                "character": character_id,
                "bone_positions": evaluation.bone_positions.iter()
                    .map(|(id, p)| serde_json::json!({"bone": id, "position": p}))
                    .collect::<Vec<_>>(),
                "ik_errors": evaluation.ik_errors.iter()
                    .map(|(id, e)| serde_json::json!({"chain": id, "error": e}))
                    .collect::<Vec<_>>(),
                "facial_values": evaluation.facial_values,
                "morph_overrides": evaluation.morph_overrides,
                "socket_positions": evaluation.socket_positions,
                "pose_hash": evaluation.pose_hash,
            }));
            Ok(())
        }
        RigCommand::Pose {
            project,
            rig: rig_id,
            blend_a,
            blend_b,
            t,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let rig = find_rig(&view, rig_id.as_deref(), None)?;
            let blended =
                match (&blend_a, &blend_b) {
                    (Some(a), Some(b)) => {
                        let pose_a =
                            rig.poses.iter().find(|p| &p.id == a).ok_or_else(|| {
                                CliError::validation(format!("unknown pose '{a}'"))
                            })?;
                        let pose_b =
                            rig.poses.iter().find(|p| &p.id == b).ok_or_else(|| {
                                CliError::validation(format!("unknown pose '{b}'"))
                            })?;
                        Some(rig::blend_poses(pose_a, pose_b, t.clamp(0.0, 1.0)))
                    }
                    _ => None,
                };
            log_event(serde_json::json!({
                "event": "rig.pose",
                "rig": rig.id,
                "poses": rig.poses.iter().map(|pose| serde_json::json!({
                    "id": pose.id,
                    "name": pose.name,
                    "bones": pose.bones.len(),
                    "thumbnail_bytes": rig::pose_thumbnail_svg(rig, pose).len(),
                })).collect::<Vec<_>>(),
                "pose_blends": rig.pose_blends,
                "blended": blended,
            }));
            Ok(())
        }
        RigCommand::Retarget {
            project,
            clip,
            frames,
            target_template,
            size,
            in_place,
            scene,
        } => {
            let (project, file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let source_rig = find_rig(&view, None, None)?.clone();
            let character_id = source_rig
                .character
                .clone()
                .ok_or_else(|| CliError::validation("rig not bound to a character".to_string()))?;
            let model = load_model(&view, &file, &character_id)?;
            let target_rig = template_rig(&target_template, size)?;
            let (poses, report) = rm_character::rigging::retarget_model_clip(
                &model,
                &source_rig,
                &target_rig,
                &clip,
                frames,
                view.fps,
                rig::RetargetOptions {
                    in_place,
                    ..rig::RetargetOptions::default()
                },
            )
            .ok_or_else(|| CliError::validation(format!("clip '{clip}' not found")))?;
            log_event(serde_json::json!({
                "event": "rig.retarget",
                "clip": clip,
                "frames": poses.len(),
                "target_template": target_template,
                "report": report,
            }));
            Ok(())
        }
        RigCommand::Export {
            project,
            rig: rig_id,
            output,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let rig = find_rig(&view, rig_id.as_deref(), None)?;
            let exported = rig::export_rig_json(rig);
            match output {
                Some(path) => {
                    let text = serde_json::to_string_pretty(&exported)
                        .map_err(|e| CliError::io(e.to_string()))?;
                    std::fs::write(&path, text).map_err(|e| CliError::io(e.to_string()))?;
                    log_event(serde_json::json!({
                        "event": "rig.export",
                        "output": path,
                        "bones": rig.bones.len(),
                    }));
                }
                None => log_event(exported),
            }
            Ok(())
        }
        RigCommand::Import {
            project: project_path,
            input,
            character,
        } => {
            let (mut project, file) = load_project(&project_path)?;
            if project.is_multi_scene() {
                return Err(CliError::validation(
                    "rig import targets single-scene projects; use session rig_import with a scene index for multi-scene".to_string(),
                ));
            }
            let text = std::fs::read_to_string(&input).map_err(|e| CliError::io(e.to_string()))?;
            let value: serde_json::Value =
                serde_json::from_str(&text).map_err(|e| CliError::validation(e.to_string()))?;
            let mut rig = rig::import_rig_json(&value).map_err(CliError::validation)?;
            if let Some(character) = character {
                rig.character = Some(character);
            }
            match project.rigs.iter_mut().find(|r| r.id == rig.id) {
                Some(existing) => *existing = rig,
                None => project.rigs.push(rig),
            }
            project
                .validate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            let ron = project.to_ron().map_err(|e| CliError::io(e.to_string()))?;
            std::fs::write(&file, ron).map_err(|e| CliError::io(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "rig.import",
                "project": file,
            }));
            Ok(())
        }
        RigCommand::Weights {
            project,
            bone,
            max_influences,
            scene,
        } => {
            let (project, file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let rig = find_rig(&view, None, None)?.clone();
            let character_id = rig
                .character
                .clone()
                .ok_or_else(|| CliError::validation("rig not bound to a character".to_string()))?;
            let model = load_model(&view, &file, &character_id)?;
            let vertices = model.vertex_influences();
            let report = rig::validate_weights(&vertices, max_influences);
            let pruned: Vec<_> = vertices
                .iter()
                .map(|influences| rig::prune_weights(influences, max_influences as usize, 0.001))
                .collect();
            let bone_name = bone.unwrap_or_else(|| "b_Head_05".to_string());
            let joint_index = rig
                .skins
                .first()
                .and_then(|skin| skin.joints.iter().position(|j| j == &bone_name))
                .unwrap_or(0);
            let weight_set = rig::export_weight_set(
                rig.skins.first().map(|s| s.mesh.as_str()).unwrap_or("mesh"),
                &bone_name,
                &vertices,
                joint_index,
            );
            log_event(serde_json::json!({
                "event": "rig.weights",
                "report": report,
                "pruned_report": rig::validate_weights(&pruned, max_influences),
                "weight_set_bone": bone_name,
                "weight_set_nonzero": weight_set.weights.iter().filter(|w| **w > 0.0).count(),
            }));
            Ok(())
        }
    }
}
