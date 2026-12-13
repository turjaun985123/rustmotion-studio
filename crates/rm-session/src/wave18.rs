//! Wave 18 assets & DCC interchange commands (RM-1601..1650):
//! probe/import-plan/import/relink/replace/deps/credits/
//! preflight/usage/export-scene/import-scene/pack/unpack/
//! matrix over `rm_core::assets`. All paths stay inside the
//! workspace root; mutations are capability-gated and the
//! project model commits through the bridge (undoable).

use std::path::PathBuf;

use rm_core::assets::{
    asset_reports, credits_manifest, credits_markdown, execute_import, interchange_matrix,
    interchange_to_project, pack_project, parse_scene_bytes, plan_import, probe_asset,
    project_to_interchange, relink_candidates, unpack_project, validate_interchange,
    verify_round_trip_format, write_glb, write_obj, write_usda, ImportOptions,
};
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str, arg_str_opt, invalid, SessionManager, SessionResult, StructuredError,
};

fn asset_err(e: rm_core::assets::AssetError) -> StructuredError {
    StructuredError::new(e.code(), e.to_string())
}

impl SessionManager {
    fn project_dir_and_model(
        &mut self,
        session_id: &str,
    ) -> SessionResult<(PathBuf, rm_core::Project)> {
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        Ok((editor.project_dir().to_path_buf(), editor.project().clone()))
    }

    pub(crate) fn cmd_asset_probe(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let path = self.resolve_in_root(arg_str(args, "path")?)?;
        let bytes = std::fs::read(&path).map_err(|e| {
            StructuredError::new("asset_not_found", format!("{}: {e}", path.display()))
        })?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        Ok(probe_asset(&name, &bytes))
    }

    pub(crate) fn cmd_asset_matrix(&mut self, _args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        Ok(interchange_matrix())
    }

    pub(crate) fn cmd_asset_import_plan(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (dir, project) = self.project_dir_and_model(session_id)?;
        let sources = self.source_paths(args)?;
        let plan = plan_import(&dir, &sources, &project.assets).map_err(asset_err)?;
        serde_json::to_value(plan)
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
    }

    fn source_paths(&self, args: &Value) -> SessionResult<Vec<PathBuf>> {
        let list = args
            .get("paths")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("missing array argument 'paths'"))?;
        let mut out = Vec::new();
        for entry in list {
            let raw = entry
                .as_str()
                .ok_or_else(|| invalid("paths entries must be strings"))?;
            out.push(self.resolve_in_root(raw)?);
        }
        Ok(out)
    }

    pub(crate) fn cmd_asset_import(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let (dir, project) = self.project_dir_and_model(session_id)?;
        let sources = self.source_paths(args)?;
        let plan = plan_import(&dir, &sources, &project.assets).map_err(asset_err)?;
        let options = ImportOptions {
            author: arg_str_opt(args, "author").unwrap_or_default().to_string(),
            license: arg_str_opt(args, "license").unwrap_or_default().to_string(),
            attribution: arg_str_opt(args, "attribution")
                .unwrap_or_default()
                .to_string(),
            source: arg_str_opt(args, "source").unwrap_or_default().to_string(),
            units: arg_str_opt(args, "units").unwrap_or_default().to_string(),
            orientation: arg_str_opt(args, "orientation")
                .unwrap_or_default()
                .to_string(),
            resolve_conflicts: arg_bool(args, "resolve_conflicts", false),
        };
        let (imported, report) = execute_import(&dir, &plan, &options).map_err(asset_err)?;
        if !imported.is_empty() {
            let mut next = project.clone();
            for asset in &imported {
                next.assets.retain(|a| a.path != asset.path);
                next.assets.push(asset.clone());
            }
            let session = self.session_mut(session_id);
            session.editor_mut()?.replace_project_model(next)?;
        }
        Ok(json!({
            "plan_counts": plan.counts,
            "imported": imported.iter().map(|a| a.path.clone()).collect::<Vec<_>>(),
            "report": report,
        }))
    }

    pub(crate) fn cmd_asset_relink(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_dir, project) = self.project_dir_and_model(session_id)?;
        let asset_path = arg_str(args, "asset")?;
        let missing = project
            .assets
            .iter()
            .find(|a| a.path == asset_path)
            .cloned()
            .ok_or_else(|| invalid(format!("asset '{asset_path}' not in inventory")))?;
        let search = self.resolve_in_root(arg_str(args, "search")?)?;
        let candidates = relink_candidates(&missing, &[search]);
        Ok(json!({
            "asset": asset_path,
            "candidates": candidates.iter().map(|(path, score, reason)| json!({
                "path": path.display().to_string(),
                "score": score,
                "reason": reason,
            })).collect::<Vec<_>>(),
        }))
    }

    pub(crate) fn cmd_asset_replace(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("write")?;
        if !arg_bool(args, "confirm_replace", false) {
            return Err(StructuredError::new(
                "approval_required",
                "asset_replace overwrites the asset file; pass confirm_replace: true",
            ));
        }
        let (dir, project) = self.project_dir_and_model(session_id)?;
        let asset_path = arg_str(args, "asset")?.to_string();
        let source = self.resolve_in_root(arg_str(args, "with")?)?;
        let bytes = std::fs::read(&source)
            .map_err(|e| StructuredError::new("asset_not_found", e.to_string()))?;
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let probe = probe_asset(&name, &bytes);
        if probe["support"] == "typed_unsupported" {
            return Err(StructuredError::new(
                "asset_unsupported",
                format!("replacement format {} is not supported", probe["format"]),
            ));
        }
        let target = dir.join(&asset_path);
        let tmp = target.with_extension("tmp-replace");
        std::fs::write(&tmp, &bytes)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        std::fs::rename(&tmp, &target)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        let mut next = project.clone();
        let hash = rm_core::sha256_hex(&bytes);
        if let Some(entry) = next.assets.iter_mut().find(|a| a.path == asset_path) {
            entry.sha256 = Some(hash.clone());
            if let Some(meta) = &mut entry.metadata {
                meta.sha256 = Some(hash.clone());
                meta.bytes = bytes.len() as u64;
                meta.revision += 1;
                meta.provenance.push(rm_core::assets::ProvenanceRecord {
                    action: "transformed".into(),
                    source: format!("replaced from {}", source.display()),
                    tool: "rustmotion asset replace".into(),
                    detail: format!("sha256 {hash}"),
                    at: String::new(),
                });
            }
        }
        let session = self.session_mut(session_id);
        session.editor_mut()?.replace_project_model(next)?;
        Ok(json!({ "asset": asset_path, "sha256": hash, "probe": probe }))
    }

    pub(crate) fn cmd_asset_reports(
        &mut self,
        session_id: &str,
        kind: &str,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (dir, project) = self.project_dir_and_model(session_id)?;
        match kind {
            "credits" => {
                let manifest = credits_manifest(&project);
                Ok(json!({
                    "manifest": manifest,
                    "markdown": credits_markdown(&manifest),
                }))
            }
            _ => Ok(asset_reports(&project, &dir)),
        }
    }

    pub(crate) fn cmd_asset_export_scene(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("export")?;
        let (_dir, project) = self.project_dir_and_model(session_id)?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let format = arg_str_opt(args, "format").unwrap_or("glb");
        let scene = project_to_interchange(&project);
        let bytes: Vec<u8> = match format {
            "glb" => write_glb(&scene).map_err(asset_err)?,
            "obj" => {
                let (obj, mtl) = write_obj(&scene);
                let mtl_path = output.with_extension("mtl");
                std::fs::write(&mtl_path, mtl)
                    .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
                obj.into_bytes()
            }
            "usda" => write_usda(&scene).into_bytes(),
            other => return Err(invalid(format!("export format '{other}' (glb|obj|usda)"))),
        };
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        }
        std::fs::write(&output, &bytes)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        // Verify by reimporting what we wrote (RM-1650).
        let name = output
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let verification = match parse_scene_bytes(&name, &bytes) {
            Ok(back) => verify_round_trip_format(&scene, &back, &format),
            Err(e) => json!({ "verified": false, "error": e.to_string() }),
        };
        Ok(json!({
            "output": output.display().to_string(),
            "format": format,
            "bytes": bytes.len(),
            "stats": scene.stats(),
            "warnings": scene.warnings,
            "verification": verification,
        }))
    }

    pub(crate) fn cmd_asset_import_scene(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("write")?;
        let input = self.resolve_in_root(arg_str(args, "path")?)?;
        let output_dir = self.resolve_in_root(arg_str(args, "output")?)?;
        let bytes = std::fs::read(&input)
            .map_err(|e| StructuredError::new("asset_not_found", e.to_string()))?;
        let name = input
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let scene = parse_scene_bytes(&name, &bytes).map_err(asset_err)?;
        let (errors, warnings) = validate_interchange(&scene);
        if !errors.is_empty() {
            return Err(StructuredError::new(
                "asset_validation",
                format!("scene validation failed: {}", errors.join("; ")),
            ));
        }
        let project_name = arg_str_opt(args, "name")
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                input
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "imported".into())
            });
        let license = arg_str_opt(args, "license").unwrap_or_default();
        let (project, glb) =
            interchange_to_project(&scene, &project_name, &name, license).map_err(asset_err)?;
        std::fs::create_dir_all(output_dir.join("assets"))
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        std::fs::write(output_dir.join("assets/scene.glb"), &glb)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        let ron = project
            .to_ron()
            .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))?;
        std::fs::write(output_dir.join("project.ron"), ron)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        Ok(json!({
            "project": output_dir.display().to_string(),
            "stats": scene.stats(),
            "warnings": warnings,
        }))
    }

    pub(crate) fn cmd_asset_pack(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("export")?;
        let (dir, _project) = self.project_dir_and_model(session_id)?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let (archive, manifest) = pack_project(&dir).map_err(asset_err)?;
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        }
        std::fs::write(&output, &archive)
            .map_err(|e| StructuredError::new("asset_io", e.to_string()))?;
        Ok(json!({
            "output": output.display().to_string(),
            "bytes": archive.len(),
            "manifest": manifest,
        }))
    }

    pub(crate) fn cmd_asset_unpack(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("write")?;
        if !arg_bool(args, "confirm_unpack", false) {
            return Err(StructuredError::new(
                "approval_required",
                "asset_unpack writes files; pass confirm_unpack: true",
            ));
        }
        let input = self.resolve_in_root(arg_str(args, "path")?)?;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let bytes = std::fs::read(&input)
            .map_err(|e| StructuredError::new("asset_not_found", e.to_string()))?;
        unpack_project(&bytes, &output).map_err(asset_err)
    }
}
