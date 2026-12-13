//! Wave 15 CLI: `rustmotion sim` inspect/validate/evaluate/
//! metrics/bake/replay/explain/ground/export/import/preset/
//! health. JSON-per-line; exit 2 validation.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_core::sim::{self, SimCache, SimQuality, SimulationSystem};
use rm_core::Project;

use crate::{load_project, log_event, CliError};

#[derive(Subcommand)]
pub enum SimCommand {
    /// Simulation summary + invariants + cache key.
    Inspect {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Validate simulation references/ranges/limits.
    Validate {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Evaluate simulation at a frame (bodies/events/metrics/
    /// state hash; --workers proves parallel = sequential).
    Evaluate {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long, default_value_t = 1)]
        workers: usize,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Preflight budgets vs hard limits.
    Metrics {
        project: PathBuf,
        #[arg(long, default_value = "standard")]
        profile: String,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Bake the simulation cache + keyframe tracks to JSON.
    Bake {
        project: PathBuf,
        #[arg(long)]
        frames: Option<u64>,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Replay a baked cache file at a frame (stale rejected).
    Replay {
        project: PathBuf,
        cache: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Explain forces on a body at a frame.
    Explain {
        project: PathBuf,
        #[arg(long)]
        body: String,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Ground height/normal query at x,z.
    Ground {
        project: PathBuf,
        #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
        x: f32,
        #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
        z: f32,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Export simulation system JSON.
    Export {
        project: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Import simulation JSON into a project (rewrites RON).
    Import {
        project: PathBuf,
        input: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Print a quality preset's effective settings.
    Preset {
        #[arg(long, default_value = "final")]
        quality: String,
    },
    /// Preflight health + compatibility + approximations.
    Health {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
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

fn load(path: &Path, scene: Option<usize>) -> Result<Project, CliError> {
    let (project, _) = load_project(path)?;
    scene_view(&project, scene)
}

pub fn cmd_sim(command: SimCommand) -> Result<(), CliError> {
    match command {
        SimCommand::Inspect { project, scene } => {
            let project = load(&project, scene)?;
            let system = &project.simulation;
            log_event(serde_json::json!({
                "event": "sim.inspect",
                "schema_version": system.schema_version,
                "enabled": system.settings.enabled,
                "quality": format!("{:?}", system.settings.quality),
                "seed": system.settings.seed,
                "bodies": system.bodies.iter().map(|b| serde_json::json!({
                    "id": b.id, "kind": format!("{:?}", b.kind),
                    "target": b.target, "mass": b.mass,
                    "collider": b.collider.kind_name(),
                    "approximation": b.collider.approximation_report(),
                })).collect::<Vec<_>>(),
                "joints": system.joints.len(),
                "force_fields": system.force_fields.len(),
                "triggers": system.triggers.len(),
                "cloths": system.cloths.len(),
                "hairs": system.hairs.len(),
                "soft_bodies": system.soft_bodies.len(),
                "emitters": system.emitters.len(),
                "destruction_groups": system.destruction.len(),
                "terrains": system.terrains.len(),
                "ragdolls": system.ragdolls.len(),
                "estimated_particles": system.estimated_particles(),
                "estimated_memory_bytes": system.estimated_memory_bytes(),
                "cache_key": project.simulation_hash(),
                "invariants": sim::SIM_INVARIANTS,
            }));
            Ok(())
        }
        SimCommand::Validate { project, scene } => {
            let project = load(&project, scene)?;
            let problems = project.simulation.validate();
            log_event(serde_json::json!({
                "event": "sim.validate",
                "valid": problems.is_empty(),
                "problems": problems,
            }));
            if problems.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(problems.join("; ")))
            }
        }
        SimCommand::Evaluate {
            project,
            frame,
            workers,
            scene,
        } => {
            let project = load(&project, scene)?;
            let evaluation = project
                .simulation
                .evaluate_workers(frame, project.fps, workers.max(1))
                .map_err(|e| CliError::validation(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "sim.evaluate",
                "frame": frame,
                "workers": workers.max(1),
                "state_hash": evaluation.hash,
                "cache_key": evaluation.cache_key,
                "bodies": evaluation.bodies,
                "events": evaluation.events,
                "metrics": evaluation.metrics,
                "primitives": evaluation.primitives.len(),
            }));
            Ok(())
        }
        SimCommand::Metrics {
            project,
            profile,
            scene,
        } => {
            let project = load(&project, scene)?;
            let metrics = project
                .simulation
                .preflight(project.duration_frames, project.fps, &profile)
                .map_err(|e| CliError::validation(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "sim.metrics",
                "profile": profile,
                "metrics": metrics,
            }));
            Ok(())
        }
        SimCommand::Bake {
            project,
            frames,
            output,
            scene,
        } => {
            let project = load(&project, scene)?;
            let frames = frames.unwrap_or(project.duration_frames);
            let cache = project
                .simulation
                .bake_cache(project.fps, frames)
                .map_err(|e| CliError::validation(e.to_string()))?;
            let tracks = project
                .simulation
                .bake_keyframes(project.fps, frames, 1)
                .map_err(|e| CliError::validation(e.to_string()))?;
            if let Some(output) = &output {
                let text = serde_json::to_string_pretty(&cache)
                    .map_err(|e| CliError::io(format!("serialize cache: {e}")))?;
                std::fs::write(output, text)
                    .map_err(|e| CliError::io(format!("write {}: {e}", output.display())))?;
            }
            log_event(serde_json::json!({
                "event": "sim.bake",
                "cache_key": cache.key,
                "frames": cache.frames.len(),
                "final_state_hash": cache.frames.last().map(|f| f.hash.clone()),
                "baked_tracks": tracks.iter().map(|t| serde_json::json!({
                    "body": t.body, "target": t.target, "keys": t.keys.len(),
                })).collect::<Vec<_>>(),
                "output": output.map(|p| p.display().to_string()),
            }));
            Ok(())
        }
        SimCommand::Replay {
            project,
            cache,
            frame,
            scene,
        } => {
            let project = load(&project, scene)?;
            let text = std::fs::read_to_string(&cache)
                .map_err(|e| CliError::io(format!("read {}: {e}", cache.display())))?;
            let cache: SimCache = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid cache: {e}")))?;
            let evaluation = project
                .simulation
                .replay_cache(&cache, frame)
                .map_err(|e| CliError::validation(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "sim.replay",
                "frame": frame,
                "state_hash": evaluation.hash,
                "bodies": evaluation.bodies,
            }));
            Ok(())
        }
        SimCommand::Explain {
            project,
            body,
            frame,
            scene,
        } => {
            let project = load(&project, scene)?;
            log_event(serde_json::json!({
                "event": "sim.explain",
                "body": body,
                "frame": frame,
                "forces": project.simulation.explain_forces(&body, frame, project.fps),
            }));
            Ok(())
        }
        SimCommand::Ground {
            project,
            x,
            z,
            scene,
        } => {
            let project = load(&project, scene)?;
            log_event(serde_json::json!({
                "event": "sim.ground",
                "x": x,
                "z": z,
                "ground": project.simulation.ground_query(x, z),
            }));
            Ok(())
        }
        SimCommand::Export {
            project,
            output,
            scene,
        } => {
            let project = load(&project, scene)?;
            let value = serde_json::json!({
                "simulation": project.simulation,
                "cache_key": project.simulation_hash(),
            });
            if let Some(output) = &output {
                let text = serde_json::to_string_pretty(&value)
                    .map_err(|e| CliError::io(format!("serialize export: {e}")))?;
                std::fs::write(output, text)
                    .map_err(|e| CliError::io(format!("write {}: {e}", output.display())))?;
            }
            log_event(serde_json::json!({
                "event": "sim.export",
                "cache_key": project.simulation_hash(),
                "output": output.map(|p| p.display().to_string()),
            }));
            Ok(())
        }
        SimCommand::Import {
            project: path,
            input,
            scene,
        } => {
            let (mut project, project_file) = load_project(&path)?;
            let text = std::fs::read_to_string(&input)
                .map_err(|e| CliError::io(format!("read {}: {e}", input.display())))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid JSON: {e}")))?;
            let inner = value.get("simulation").cloned().unwrap_or(value);
            let system: SimulationSystem = serde_json::from_value(inner)
                .map_err(|e| CliError::validation(format!("invalid simulation: {e}")))?;
            let system = system
                .migrate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            let problems = system.validate();
            if !problems.is_empty() {
                return Err(CliError::validation(problems.join("; ")));
            }
            if project.is_multi_scene() {
                let index = scene.unwrap_or(0);
                if index >= project.scenes.len() {
                    return Err(CliError::validation(format!(
                        "scene index {index} out of range"
                    )));
                }
                project.scenes[index].simulation = system;
            } else {
                project.simulation = system;
            }
            project
                .validate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            let ron = project
                .to_ron()
                .map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::write(&project_file, ron)
                .map_err(|e| CliError::io(format!("write {}: {e}", path.display())))?;
            log_event(serde_json::json!({
                "event": "sim.import",
                "project": path.display().to_string(),
                "cache_key": project.simulation_hash(),
            }));
            Ok(())
        }
        SimCommand::Preset { quality } => {
            let preset = match quality.as_str() {
                "preview" => SimQuality::Preview,
                "review" => SimQuality::Review,
                "final" => SimQuality::Final,
                "low-resource" | "low_resource" => SimQuality::LowResource,
                other => {
                    return Err(CliError::validation(format!(
                        "unknown quality '{other}' (preview|review|final|low-resource)"
                    )))
                }
            };
            let mut system = SimulationSystem::default();
            system.settings.quality = preset;
            log_event(serde_json::json!({
                "event": "sim.preset",
                "quality": format!("{:?}", preset),
                "effective_substeps": system.settings.effective_substeps(),
                "effective_iterations": system.settings.effective_iterations(),
                "particle_cap": system.settings.effective_particle_cap(),
                "limits": system.settings.limits,
            }));
            Ok(())
        }
        SimCommand::Health { project, scene } => {
            let project = load(&project, scene)?;
            let problems = project.simulation.validate();
            let standard =
                project
                    .simulation
                    .preflight(project.duration_frames, project.fps, "standard");
            let low =
                project
                    .simulation
                    .preflight(project.duration_frames, project.fps, "low-resource");
            log_event(serde_json::json!({
                "event": "sim.health",
                "valid": problems.is_empty(),
                "problems": problems,
                "standard_preflight_ok": standard.is_ok(),
                "low_resource_preflight_ok": low.is_ok(),
                "compatibility": project.simulation.compatibility_report(),
            }));
            if problems.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(problems.join("; ")))
            }
        }
    }
}
