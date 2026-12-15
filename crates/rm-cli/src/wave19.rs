//! Wave 19 CLI: `rustmotion export-web` + `rustmotion web`
//! capabilities/embed-code/three-convert (RM-1651..1700).
//! The bundle is a deployable static site: player page, JS
//! runtime, wasm core, project, assets, and a hash manifest.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::json;

use crate::{load_project, log_event, project_dir, CliError};

const RUSTMOTION_JS: &str = include_str!("../../../web/src/rustmotion.js");
const PLAYER_JS: &str = include_str!("../../../web/src/player.js");
const WORKER_JS: &str = include_str!("../../../web/src/worker.js");
const TYPES_DTS: &str = include_str!("../../../web/src/rustmotion.d.ts");
/// OFL Noto Sans Bengali so Bangla captions never tofu on
/// systems without a Bengali font (same face as native burn-in).
const BENGALI_FONT: &[u8] =
    include_bytes!("../../rm-compositor/assets/fonts/NotoSansBengali-Regular.ttf");

#[derive(Subcommand)]
pub enum WebCommand {
    /// Report web runtime tiers/features/limits as JSON.
    Capabilities {
        #[arg(long)]
        webgpu: bool,
        #[arg(long)]
        webgl2: bool,
    },
    /// Generate iframe embed code for a deployed bundle URL.
    EmbedCode {
        url: String,
        #[arg(long, default_value_t = 960)]
        width: u32,
        #[arg(long, default_value_t = 540)]
        height: u32,
        #[arg(long, default_value = "RustMotion scene")]
        title: String,
    },
    /// Convert a Three.js scene JSON or JS/TS source subset
    /// to a project RON plus equivalent RMScript (same shared
    /// converter the browser build uses).
    ThreeConvert {
        /// Three.js scene JSON or JS/TS source file.
        scene: PathBuf,
        /// Output `.ron` file (or project directory).
        #[arg(long)]
        output: PathBuf,
        /// Also write the equivalent RMScript here.
        #[arg(long, alias = "rmscript")]
        rms: Option<PathBuf>,
        /// Also write the conversion report JSON here.
        #[arg(long)]
        report: Option<PathBuf>,
        /// Cross-check the RMS leg through a session.
        #[arg(long)]
        verify: bool,
    },
}

pub fn cmd_web(command: WebCommand) -> Result<(), CliError> {
    match command {
        WebCommand::Capabilities { webgpu, webgl2 } => {
            let mut runtime = rm_web::runtime::WebRuntime::new();
            let caps = runtime.handle(&json!({
                "cmd": "capabilities", "webgpu": webgpu, "webgl2": webgl2,
                "workers": true, "storage": true
            }));
            log_event(json!({"event": "web_capabilities", "capabilities": caps}));
            Ok(())
        }
        WebCommand::EmbedCode {
            url,
            width,
            height,
            title,
        } => {
            let code = embed_code(&url, width, height, &title);
            log_event(json!({"event": "embed_code", "code": code}));
            Ok(())
        }
        WebCommand::ThreeConvert {
            scene,
            output,
            rms,
            report,
            verify,
        } => {
            let converted = crate::wave10::convert_three_input(&scene)?;
            let project_dir = crate::wave10::write_converted(
                &converted,
                &output,
                rms.as_deref(),
                report.as_deref(),
            )?;
            let mut event = json!({
                "event": "three_converted",
                "output": output.display().to_string(),
                "rms": rms.as_ref().map(|p| p.display().to_string()),
                "report": converted.report.to_json(),
                "warnings": converted.warnings,
            });
            if verify {
                let verification = crate::wave10::verify_rms_leg(&converted, &project_dir)?;
                let matched =
                    verification["hash_match"] == true && verification["stats_match"] == true;
                event["verify"] = verification;
                log_event(event);
                if !matched {
                    return Err(CliError::verify(
                        "RMS leg does not match RON leg (see verify diff in event)",
                    ));
                }
                return Ok(());
            }
            log_event(event);
            Ok(())
        }
    }
}

pub fn embed_code(url: &str, width: u32, height: u32, title: &str) -> String {
    let escaped_title = title.replace('"', "&quot;");
    format!(
        "<iframe src=\"{url}\" width=\"{width}\" height=\"{height}\" \
         title=\"{escaped_title}\" loading=\"lazy\" \
         allow=\"fullscreen\" sandbox=\"allow-scripts allow-same-origin\" \
         style=\"border:0;max-width:100%\"></iframe>"
    )
}

fn index_html(name: &str) -> String {
    let escaped = name.replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escaped} — RustMotion web player</title>
<style>
  @font-face {{ font-family:'Noto Sans Bengali'; src:url('fonts/NotoSansBengali-Regular.ttf') format('truetype'); font-display:swap; }}
  body {{ margin:0; background:#0b0e14; color:#e8ecf4; font-family:'Noto Sans Bengali',system-ui,sans-serif; }}
  #app {{ max-width:960px; margin:0 auto; padding:16px; }}
  canvas {{ width:100%; height:auto; display:block; }}
  #selftest-results {{ white-space:pre-wrap; font-size:12px; }}
</style>
</head>
<body>
<main id="app" aria-label="RustMotion player"></main>
<pre id="selftest-results" hidden></pre>
<script type="module">
import {{ createPlayer }} from './player.js';
const params = new URLSearchParams(location.search);
const player = createPlayer(document.getElementById('app'), {{
  wasmUrl: 'rm_web.wasm',
  projectUrl: 'project.ron',
  captions: params.get('captions') !== '0',
  debug: true,
  deepLink: true,
}});
window.__player = player;
if (params.get('selftest') === '1') {{
  // Top-level await: module completion (and thus window load)
  // waits for the self-test, so headless dump-dom/screenshot
  // capture the finished state deterministically.
  {{
    const results = {{ ok: false, steps: [] }};
    try {{
      const runtime = await player.ready;
      results.steps.push('loaded');
      const frame = Number(params.get('frame') || '30');
      player.seek(frame);
      const snap1 = await player.snapshot();
      results.tier = snap1.tier;
      results.hash = snap1.hash;
      results.subtitle = snap1.subtitle;
      results.stats = snap1.stats;
      const raw = runtime.evaluate(frame);
      results.vertexCount = raw.vertex_count;
      results.background = raw.background;
      results.view = raw.view;
      results.proj = raw.proj;
      results.vertexSample = raw.vertices.slice(0, 21);
      results.steps.push('seek+snapshot');
      player.setParameter('camera.fov_degrees', 60);
      const snap2 = await player.snapshot();
      results.parameterChangedHash = snap2.hash !== snap1.hash;
      results.steps.push('setParameter');
      player.setParameter('captions.enabled', false);
      const snap3 = await player.snapshot();
      results.captionsOff = snap3.subtitle === null;
      results.steps.push('captions-off');
      const state = runtime.state();
      results.state = state;
      results.ok = Boolean(snap1.hash) && results.parameterChangedHash;
    }} catch (error) {{
      results.error = String(error && error.message || error);
    }}
    const el = document.getElementById('selftest-results');
    el.hidden = false;
    el.textContent = 'SELFTEST ' + JSON.stringify(results);
    document.title = results.ok ? 'SELFTEST OK' : 'SELFTEST FAIL';
    // Restore presentation state for screenshots: captions on,
    // default fov, seeked frame drawn.
    player.setParameter('captions.enabled', true);
    player.setParameter('camera.fov_degrees', 45);
    player.seek(Number(params.get('frame') || '30'));
    await player.snapshot();
  }}
}}
</script>
</body>
</html>
"#
    )
}

const HEADERS: &str = "\
# RustMotion web bundle cache/security headers (Netlify-style;\n\
# translate for nginx/Apache per docs/WEB.md).\n\
/rm_web.wasm\n\
  Cache-Control: public, max-age=31536000, immutable\n\
  Content-Type: application/wasm\n\
/rustmotion.js\n\
  Cache-Control: public, max-age=31536000, immutable\n\
/player.js\n\
  Cache-Control: public, max-age=31536000, immutable\n\
/worker.js\n\
  Cache-Control: public, max-age=31536000, immutable\n\
/index.html\n\
  Cache-Control: no-cache\n\
  Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; worker-src 'self' blob:; frame-ancestors *\n\
/manifest.json\n\
  Cache-Control: no-cache\n\
/project.ron\n\
  Cache-Control: no-cache\n";

const DEPLOY_README: &str = "\
# RustMotion web bundle\n\n\
Serve this directory with any static host. Requirements:\n\
- `.wasm` served as `application/wasm` (streaming compile;\n\
  the loader falls back to ArrayBuffer instantiation).\n\
- HTTPS (or localhost) for WebGPU/workers/IndexedDB.\n\
- No COOP/COEP needed: the runtime does not use\n\
  SharedArrayBuffer. Tighten `frame-ancestors` in `_headers`\n\
  if the bundle must not be embedded by third parties.\n\
- Cache: wasm/JS are content-versioned by manifest hash and\n\
  immutable; index/manifest/project revalidate. See\n\
  docs/WEB.md in the RustMotion repo for the full matrix.\n";

fn find_wasm(explicit: Option<&Path>) -> Result<PathBuf, CliError> {
    if let Some(path) = explicit {
        if path.is_file() {
            return Ok(path.to_path_buf());
        }
        return Err(CliError::validation(format!(
            "wasm file not found: {}",
            path.display()
        )));
    }
    let candidates = [
        "target/wasm32-unknown-unknown/release/rm_web.wasm",
        "target/wasm32-unknown-unknown/debug/rm_web.wasm",
    ];
    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(CliError::validation(
        "rm_web.wasm not found; build it with \
         `cargo build -p rm-web --target wasm32-unknown-unknown --release` \
         or pass --wasm <path>",
    ))
}

fn copy_tree(source: &Path, dest: &Path, copied: &mut Vec<PathBuf>) -> Result<(), CliError> {
    if !source.exists() {
        return Ok(());
    }
    if source.is_file() {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CliError::io(format!("{}: {e}", parent.display())))?;
        }
        std::fs::copy(source, dest)
            .map_err(|e| CliError::io(format!("{}: {e}", source.display())))?;
        copied.push(dest.to_path_buf());
        return Ok(());
    }
    let entries = std::fs::read_dir(source)
        .map_err(|e| CliError::io(format!("{}: {e}", source.display())))?;
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        let name = path.file_name().unwrap_or_default();
        copy_tree(&path, &dest.join(name), copied)?;
    }
    Ok(())
}

/// `rustmotion export-web <project> --output <dir> [--wasm <path>]`
pub fn cmd_export_web(
    project_path: &Path,
    output: &Path,
    wasm: Option<&Path>,
) -> Result<(), CliError> {
    let (project, file) = load_project(project_path)?;
    let dir = project_dir(&file);
    let wasm_path = find_wasm(wasm)?;
    std::fs::create_dir_all(output)
        .map_err(|e| CliError::io(format!("{}: {e}", output.display())))?;

    let mut written: Vec<PathBuf> = Vec::new();
    let mut write = |relative: &str, bytes: &[u8]| -> Result<(), CliError> {
        let path = output.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CliError::io(format!("{}: {e}", parent.display())))?;
        }
        std::fs::write(&path, bytes)
            .map_err(|e| CliError::io(format!("{}: {e}", path.display())))?;
        written.push(path);
        Ok(())
    };

    write("index.html", index_html(&project.name).as_bytes())?;
    write("rustmotion.js", RUSTMOTION_JS.as_bytes())?;
    write("player.js", PLAYER_JS.as_bytes())?;
    write("worker.js", WORKER_JS.as_bytes())?;
    write("rustmotion.d.ts", TYPES_DTS.as_bytes())?;
    write("fonts/NotoSansBengali-Regular.ttf", BENGALI_FONT)?;
    write("_headers", HEADERS.as_bytes())?;
    write("README-DEPLOY.md", DEPLOY_README.as_bytes())?;
    write(
        "embed.html",
        embed_code("./index.html", 960, 540, &project.name).as_bytes(),
    )?;

    let ron = std::fs::read(&file).map_err(|e| CliError::io(format!("{}: {e}", file.display())))?;
    write("project.ron", &ron)?;

    let wasm_bytes = std::fs::read(&wasm_path)
        .map_err(|e| CliError::io(format!("{}: {e}", wasm_path.display())))?;
    write("rm_web.wasm", &wasm_bytes)?;

    // Project assets: assets/ tree plus every referenced path.
    let mut copied: Vec<PathBuf> = Vec::new();
    copy_tree(&dir.join("assets"), &output.join("assets"), &mut copied)?;
    for asset in &project.assets {
        let source = dir.join(&asset.path);
        let dest = output.join(&asset.path);
        if source.is_file() && !dest.exists() {
            copy_tree(&source, &dest, &mut copied)?;
        }
    }
    written.extend(copied);

    // Manifest with per-file hashes (sorted, deterministic).
    written.sort();
    written.dedup();
    let mut files = Vec::new();
    let mut total_bytes = 0u64;
    for path in &written {
        let bytes =
            std::fs::read(path).map_err(|e| CliError::io(format!("{}: {e}", path.display())))?;
        total_bytes += bytes.len() as u64;
        let relative = path
            .strip_prefix(output)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        files.push(json!({
            "path": relative,
            "bytes": bytes.len(),
            "sha256": rm_core::sha256_hex(&bytes)
        }));
    }
    let manifest = json!({
        "name": project.name,
        "generated_by": "rustmotion export-web",
        "runtime": {"abi": rm_web::ABI_VERSION, "tier_order": ["webgpu", "webgl2", "canvas2d"]},
        "project": {
            "width": project.width, "height": project.height,
            "fps": project.fps,
            "duration_frames": project.computed_duration_frames(),
            "format_version": project.format_version
        },
        "cache": {
            "immutable": ["rm_web.wasm", "rustmotion.js", "player.js", "worker.js"],
            "revalidate": ["index.html", "manifest.json", "project.ron"]
        },
        "files": files,
        "total_bytes": total_bytes
    });
    let manifest_text = serde_json::to_string_pretty(&manifest).unwrap_or_default();
    std::fs::write(output.join("manifest.json"), &manifest_text)
        .map_err(|e| CliError::io(format!("manifest.json: {e}")))?;

    log_event(json!({
        "event": "web_exported",
        "output": output.display().to_string(),
        "files": files.len() + 1,
        "total_bytes": total_bytes + manifest_text.len() as u64,
        "wasm_bytes": wasm_bytes.len(),
        "project": project.name
    }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embed_code_escapes_title() {
        let code = embed_code("https://example.com/scene/", 800, 450, "a \"quoted\" title");
        assert!(code.contains("sandbox=\"allow-scripts allow-same-origin\""));
        assert!(code.contains("&quot;quoted&quot;"));
        assert!(code.contains("width=\"800\""));
    }

    #[test]
    fn index_html_has_selftest_and_player() {
        let html = index_html("demo <scene>");
        assert!(html.contains("createPlayer"));
        assert!(html.contains("SELFTEST"));
        assert!(html.contains("demo &lt;scene&gt;"));
        assert!(!html.contains("<scene>"));
    }
}
