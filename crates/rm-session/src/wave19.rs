//! Wave 19 web runtime commands (RM-1651..1700):
//! web_capabilities / web_bundle_plan / web_embed_code.
//! All read-only: bundle writing stays in the CLI
//! (`rustmotion export-web`) so session/MCP never writes a
//! deployable site implicitly.

use serde_json::{json, Value};

use crate::{arg_bool, arg_str_opt, SessionManager, SessionResult, StructuredError};

impl SessionManager {
    pub(crate) fn cmd_web_capabilities(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let mut runtime = rm_web::runtime::WebRuntime::new();
        Ok(runtime.handle(&json!({
            "cmd": "capabilities",
            "webgpu": arg_bool(args, "webgpu", false),
            "webgl2": arg_bool(args, "webgl2", false),
            "workers": arg_bool(args, "workers", false),
            "storage": arg_bool(args, "storage", false)
        })))
    }

    pub(crate) fn cmd_web_bundle_plan(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let editor = session.editor()?;
        let project = editor.project();
        let dir = editor.project_dir().to_path_buf();
        let mut assets = Vec::new();
        let mut total_asset_bytes = 0u64;
        for asset in &project.assets {
            let path = dir.join(&asset.path);
            let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            total_asset_bytes += bytes;
            assets.push(json!({
                "path": asset.path,
                "bytes": bytes,
                "exists": path.is_file(),
                "sha256": asset.sha256
            }));
        }
        Ok(json!({
            "project": project.name,
            "width": project.width,
            "height": project.height,
            "fps": project.fps,
            "duration_frames": project.computed_duration_frames(),
            "bundle_files": [
                "index.html", "rustmotion.js", "player.js", "worker.js",
                "rustmotion.d.ts", "rm_web.wasm", "project.ron",
                "manifest.json", "_headers", "embed.html", "README-DEPLOY.md"
            ],
            "assets": assets,
            "total_asset_bytes": total_asset_bytes,
            "tier_order": ["webgpu", "webgl2", "canvas2d"],
            "command": "rustmotion export-web <project> --output <dir> --wasm <rm_web.wasm>",
            "notes": [
                "character meshes render as placement proxies in the web tier (docs/WEB.md)",
                "no COOP/COEP required; HTTPS or localhost for WebGPU/workers"
            ]
        }))
    }

    pub(crate) fn cmd_web_embed_code(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let url = arg_str_opt(args, "url").ok_or_else(|| {
            StructuredError::new("invalid_argument", "url is required")
                .hint("pass the deployed bundle URL")
        })?;
        let width = args["width"].as_u64().unwrap_or(960);
        let height = args["height"].as_u64().unwrap_or(540);
        let title = arg_str_opt(args, "title").unwrap_or("RustMotion scene");
        let escaped = title.replace('"', "&quot;");
        Ok(json!({
            "code": format!(
                "<iframe src=\"{url}\" width=\"{width}\" height=\"{height}\" title=\"{escaped}\" loading=\"lazy\" allow=\"fullscreen\" sandbox=\"allow-scripts allow-same-origin\" style=\"border:0;max-width:100%\"></iframe>"
            ),
            "postmessage": {
                "control": ["play", "pause", "seek", "setParameter", "snapshot", "getState"],
                "events": ["ready", "timeupdate", "ended", "error", "state"],
                "origin_policy": "same-origin by default; set allowedOrigins on the player"
            }
        }))
    }
}
