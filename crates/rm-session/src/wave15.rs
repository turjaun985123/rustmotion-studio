//! Wave 15 simulation commands (RM-1451..1500): state,
//! inspect, validate, evaluate, body/joint/emitter upserts,
//! bake/replay, metrics, explain, ground query, export/import,
//! health. All mutations go through typed bridge edits.

use rm_core::sim::{self, Joint, ParticleEmitter, RigidBody, SimulationSystem};
use rm_core::Project;
use rm_editor_bridge::Edit;
use serde_json::{json, Value};

use crate::{arg_str_opt, arg_u64_opt, invalid, SessionManager, SessionResult, StructuredError};

fn parse<T: serde::de::DeserializeOwned>(value: &Value, what: &str) -> SessionResult<T> {
    serde_json::from_value(value.clone()).map_err(|e| invalid(format!("invalid {what}: {e}")))
}

impl SessionManager {
    fn sim_project(&mut self, session_id: &str, args: &Value) -> SessionResult<Project> {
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

    fn apply_sim_edit(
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

    pub(crate) fn cmd_sim_state(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let system = &project.simulation;
        Ok(json!({
            "schema_version": system.schema_version,
            "enabled": system.settings.enabled,
            "quality": format!("{:?}", system.settings.quality),
            "seed": system.settings.seed,
            "timestep": system.settings.timestep,
            "substeps": system.settings.substeps,
            "solver_iterations": system.settings.solver_iterations,
            "bodies": system.bodies.iter().map(|body| json!({
                "id": body.id,
                "kind": format!("{:?}", body.kind),
                "target": body.target,
                "mass": body.mass,
                "collider": body.collider.kind_name(),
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
            "cache": system.cache,
            "invariants": sim::SIM_INVARIANTS,
        }))
    }

    pub(crate) fn cmd_sim_inspect(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let evaluation = project
            .simulation_evaluation(frame)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(json!({
            "frame": frame,
            "evaluation": evaluation,
        }))
    }

    pub(crate) fn cmd_sim_validate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let problems = project.simulation.validate();
        Ok(json!({
            "valid": problems.is_empty(),
            "problems": problems,
            "invariants": sim::SIM_INVARIANTS,
        }))
    }

    pub(crate) fn cmd_sim_evaluate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let workers = arg_u64_opt(args, "workers").unwrap_or(1) as usize;
        let evaluation = project
            .simulation
            .evaluate_workers(frame, project.fps, workers.max(1))
            .map_err(|e| invalid(e.to_string()))?;
        Ok(json!({
            "frame": frame,
            "workers": workers.max(1),
            "state_hash": evaluation.hash,
            "cache_key": evaluation.cache_key,
            "bodies": evaluation.bodies,
            "events": evaluation.events,
            "metrics": evaluation.metrics,
            "primitives": evaluation.primitives.len(),
        }))
    }

    pub(crate) fn cmd_sim_set(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let system: SimulationSystem = parse(
            args.get("simulation")
                .ok_or_else(|| invalid("simulation required"))?,
            "simulation",
        )?;
        let problems = system.validate();
        if let Some(problem) = problems.first() {
            return Err(invalid(problem.clone()));
        }
        self.apply_sim_edit(
            session_id,
            args,
            Edit::SetSimulation {
                simulation: Box::new(system),
            },
            "sim_set",
        )
    }

    pub(crate) fn cmd_sim_body_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let body: RigidBody = parse(
            args.get("body").ok_or_else(|| invalid("body required"))?,
            "body",
        )?;
        self.apply_sim_edit(
            session_id,
            args,
            Edit::UpsertSimBody { body },
            "sim_body_set",
        )
    }

    pub(crate) fn cmd_sim_body_delete(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let id = arg_str_opt(args, "id")
            .ok_or_else(|| invalid("id required"))?
            .to_string();
        self.apply_sim_edit(
            session_id,
            args,
            Edit::DeleteSimBody { id },
            "sim_body_delete",
        )
    }

    pub(crate) fn cmd_sim_joint_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let joint: Joint = parse(
            args.get("joint").ok_or_else(|| invalid("joint required"))?,
            "joint",
        )?;
        self.apply_sim_edit(
            session_id,
            args,
            Edit::UpsertSimJoint { joint },
            "sim_joint_set",
        )
    }

    pub(crate) fn cmd_sim_emitter_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let emitter: ParticleEmitter = parse(
            args.get("emitter")
                .ok_or_else(|| invalid("emitter required"))?,
            "emitter",
        )?;
        self.apply_sim_edit(
            session_id,
            args,
            Edit::UpsertSimEmitter { emitter },
            "sim_emitter_set",
        )
    }

    pub(crate) fn cmd_sim_bake(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let frames = arg_u64_opt(args, "frames").unwrap_or(project.duration_frames);
        let cache = project
            .simulation
            .bake_cache(project.fps, frames)
            .map_err(|e| invalid(e.to_string()))?;
        let tracks = project
            .simulation
            .bake_keyframes(project.fps, frames, 1)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(json!({
            "cache_key": cache.key,
            "frames": cache.frames.len(),
            "final_state_hash": cache.frames.last().map(|f| f.hash.clone()),
            "baked_tracks": tracks.len(),
            "cache": cache,
        }))
    }

    pub(crate) fn cmd_sim_replay(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let cache: sim::SimCache = parse(
            args.get("cache").ok_or_else(|| invalid("cache required"))?,
            "cache",
        )?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let evaluation = project
            .simulation
            .replay_cache(&cache, frame)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(json!({
            "frame": frame,
            "state_hash": evaluation.hash,
            "bodies": evaluation.bodies,
        }))
    }

    pub(crate) fn cmd_sim_metrics(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let profile = arg_str_opt(args, "profile").unwrap_or("standard");
        let metrics = project
            .simulation
            .preflight(project.duration_frames, project.fps, profile)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(serde_json::to_value(metrics).unwrap_or(Value::Null))
    }

    pub(crate) fn cmd_sim_explain(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let body = arg_str_opt(args, "body").unwrap_or("");
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        Ok(json!({
            "body": body,
            "frame": frame,
            "forces": project.simulation.explain_forces(body, frame, project.fps),
        }))
    }

    pub(crate) fn cmd_sim_ground(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let x = args.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let z = args.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        Ok(json!({
            "x": x,
            "z": z,
            "ground": project.simulation.ground_query(x, z),
        }))
    }

    pub(crate) fn cmd_sim_export(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        Ok(json!({
            "simulation": project.simulation,
            "cache_key": project.simulation_hash(),
        }))
    }

    pub(crate) fn cmd_sim_import(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let value = args
            .get("simulation")
            .ok_or_else(|| invalid("simulation required"))?;
        let system: SimulationSystem = parse(value, "simulation")?;
        let system = system.migrate().map_err(|e| invalid(e.to_string()))?;
        let problems = system.validate();
        if let Some(problem) = problems.first() {
            return Err(invalid(problem.clone()));
        }
        self.apply_sim_edit(
            session_id,
            args,
            Edit::SetSimulation {
                simulation: Box::new(system),
            },
            "sim_import",
        )
    }

    pub(crate) fn cmd_sim_health(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.sim_project(session_id, args)?;
        let problems = project.simulation.validate();
        let standard =
            project
                .simulation
                .preflight(project.duration_frames, project.fps, "standard");
        let low =
            project
                .simulation
                .preflight(project.duration_frames, project.fps, "low-resource");
        Ok(json!({
            "valid": problems.is_empty(),
            "problems": problems,
            "standard_preflight": standard.as_ref().map(|m| json!({
                "ok": true, "bodies": m.bodies, "steps": m.steps,
            })).unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() })),
            "low_resource_preflight": low.as_ref().map(|m| json!({
                "ok": true, "bodies": m.bodies, "steps": m.steps,
            })).unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() })),
            "compatibility": project.simulation.compatibility_report(),
            "collider_approximations": project.simulation.bodies.iter().map(|body| json!({
                "body": body.id,
                "report": body.collider.approximation_report(),
            })).collect::<Vec<_>>(),
        }))
    }
}
