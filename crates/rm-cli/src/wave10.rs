//! Wave 10 CLI surfaces: renderer capabilities, render graph,
//! contract check, benchmarks, Three.js parity fixtures and
//! migration bridge. JSON-per-line output like the rest of the
//! CLI; exit 2 validation, 3 render/GPU, 4 I/O.

use std::path::PathBuf;

use clap::Subcommand;
use rm_core::render_graph::{
    feature_matrix, graph_for_project, AdapterPreference, BackendTier, PostEffect, RendererContract,
};
use rm_core::three::ConvertedScene;
use rm_core::ToneMapping;
use rm_render::parity::{
    convert_three_scene, fox_parity_project, product_scene_three_json, render_fox_parity,
    render_parity_fixtures, run_bench,
};
use rm_render::{enumerate_adapters, frame_hash, LoadedAssets, Renderer};

use crate::{load_project, log_event, project_dir, CliError};

#[derive(Subcommand)]
pub enum RendererCommand {
    /// Adapter enumeration, scoring, selected adapter, limits,
    /// features, and the native/WebGPU/WebGL2 feature matrix.
    Capabilities {
        /// Require the software (fallback) adapter — CI proof mode.
        #[arg(long)]
        force_fallback_adapter: bool,
        /// Adapter name substring to select.
        #[arg(long)]
        adapter: Option<String>,
        /// Backend filter (Vulkan, Metal, Gl, ...).
        #[arg(long)]
        backend: Option<String>,
    },
    /// Declared render graph for a project frame (passes,
    /// transient resources, lifetimes, aliasing plan).
    Graph {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        /// json | text
        #[arg(long, default_value = "json")]
        format: String,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
    },
    /// Validate a renderer configuration against the contract;
    /// unsupported combinations exit 2 with a typed code.
    Contract {
        /// native | webgpu | webgl2
        #[arg(long, default_value = "native")]
        backend: String,
        #[arg(long, default_value_t = 640)]
        width: u32,
        #[arg(long, default_value_t = 360)]
        height: u32,
        #[arg(long, default_value_t = 1)]
        msaa: u32,
        #[arg(long)]
        hdr: bool,
        #[arg(long, default_value_t = 1)]
        shadow_cascades: u32,
        /// Comma list: bloom,depth_of_field,motion_blur,grading,vignette
        #[arg(long)]
        post: Option<String>,
        #[arg(long)]
        storage_buffers: bool,
        /// none | aces | reinhard
        #[arg(long, default_value = "none")]
        tone_mapping: String,
    },
    /// Renderer benchmark suite (scene sizes, instancing,
    /// shadow/post) with deterministic frame hashes. CI numbers
    /// are llvmpipe software rendering, labeled as such.
    Bench {
        #[arg(long)]
        force_fallback_adapter: bool,
        /// Also write the full report JSON here.
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Three.js parity fixtures + product scene: render stills
    /// and a report (hashes, draw calls, culling) into a dir.
    Parity {
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        force_fallback_adapter: bool,
        /// Fox.glb asset for the skinning/animation fixture
        /// (copied reference only; rendered from its directory).
        #[arg(long)]
        fox_asset: Option<PathBuf>,
    },
    /// Convert a Three.js scene JSON or JS/TS source
    /// (documented subset) into a RustMotion project (RON)
    /// plus equivalent RMScript, with a converted/skipped/
    /// manual report.
    ThreeConvert {
        input: PathBuf,
        /// Output project directory (created; project.ron
        /// inside) or a `.ron` file path.
        #[arg(long)]
        output: PathBuf,
        /// Also write the equivalent RMScript here.
        #[arg(long, alias = "rms")]
        rmscript: Option<PathBuf>,
        /// Also write the conversion report JSON here.
        #[arg(long)]
        report: Option<PathBuf>,
        /// Cross-check: run the RMScript through a session on a
        /// blank project and require the resulting project hash
        /// + scene stats to match the RON leg.
        #[arg(long)]
        verify: bool,
    },
    /// Device-loss recovery drill: render, simulate loss
    /// (typed error), restart, render again, hashes must match.
    DeviceLossDrill {
        project: PathBuf,
        #[arg(long)]
        force_fallback_adapter: bool,
    },
}

fn render_error(error: rm_render::RenderError) -> CliError {
    CliError::render(error.to_string())
}

/// Convert a Three.js input file: `.json` scene description or
/// `.js`/`.ts`/`.mjs` source (documented subset).
pub(crate) fn convert_three_input(input: &std::path::Path) -> Result<ConvertedScene, CliError> {
    let text = std::fs::read_to_string(input)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", input.display())))?;
    let extension = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match extension.as_str() {
        "js" | "ts" | "mjs" | "tsx" | "jsx" => rm_core::three_source::convert_three_source(&text)
            .map_err(|e| CliError::validation(e.to_string())),
        _ => {
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid JSON: {e}")))?;
            convert_three_scene(&value).map_err(|e| CliError::validation(e.to_string()))
        }
    }
}

/// Write RON (+ optional RMS/report). `output` is a project
/// directory, or a `.ron` file path. Returns the project
/// directory (for verify scratch space).
pub(crate) fn write_converted(
    converted: &ConvertedScene,
    output: &std::path::Path,
    rmscript: Option<&std::path::Path>,
    report: Option<&std::path::Path>,
) -> Result<PathBuf, CliError> {
    let ron = converted
        .project
        .to_ron()
        .map_err(|e| CliError::validation(e.to_string()))?;
    // RON parse-back validation (the written form must load).
    rm_core::Project::from_ron(&ron)
        .map_err(|e| CliError::validation(format!("converted RON does not parse back: {e}")))?;
    let project_dir = if output.extension().and_then(|e| e.to_str()) == Some("ron") {
        if let Some(parent) = output.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    CliError::io(format!("cannot create {}: {e}", parent.display()))
                })?;
            }
        }
        std::fs::write(output, ron)
            .map_err(|e| CliError::io(format!("cannot write {}: {e}", output.display())))?;
        output
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::fs::create_dir_all(output)
            .map_err(|e| CliError::io(format!("cannot create {}: {e}", output.display())))?;
        std::fs::write(output.join("project.ron"), ron).map_err(|e| CliError::io(e.to_string()))?;
        output.to_path_buf()
    };
    if let Some(path) = rmscript {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    CliError::io(format!("cannot create {}: {e}", parent.display()))
                })?;
            }
        }
        std::fs::write(path, &converted.rmscript)
            .map_err(|e| CliError::io(format!("cannot write {}: {e}", path.display())))?;
    }
    if let Some(path) = report {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    CliError::io(format!("cannot create {}: {e}", parent.display()))
                })?;
            }
        }
        let text = serde_json::to_string_pretty(&converted.report.to_json())
            .map_err(|e| CliError::io(e.to_string()))?;
        std::fs::write(path, text)
            .map_err(|e| CliError::io(format!("cannot write {}: {e}", path.display())))?;
    }
    Ok(project_dir)
}

/// Canonical project hash for RON-vs-RMS comparison: UIDs
/// stripped (session assigns its own), parents by name, nodes
/// in canonical order, serialized RON hashed.
fn canonical_project_ron(project: &rm_core::Project) -> Result<String, CliError> {
    let mut normalized = project.clone();
    let uid_to_name: std::collections::BTreeMap<String, String> = normalized
        .nodes
        .iter()
        .filter(|n| !n.uid.is_empty())
        .map(|n| (n.uid.clone(), n.name.clone()))
        .collect();
    for node in &mut normalized.nodes {
        if let Some(parent) = &node.parent {
            if let Some(name) = uid_to_name.get(parent) {
                node.parent = Some(name.clone());
            }
        }
        node.uid = String::new();
    }
    if let Some(dir) = &mut normalized.lights.directional {
        dir.uid = String::new();
    }
    for light in &mut normalized.lights.point {
        light.uid = String::new();
    }
    for light in &mut normalized.lights.spot {
        light.uid = String::new();
    }
    for light in &mut normalized.lights.area {
        light.uid = String::new();
    }
    for track in &mut normalized.tracks {
        track.uid = String::new();
    }
    let ron = normalized
        .to_ron()
        .map_err(|e| CliError::validation(e.to_string()))?;
    Ok(canonicalize_negative_zero(&ron))
}

/// `-0.0` and `0.0` are the same value; the converter can
/// produce signed zero (e.g. negated rotation components)
/// while the RMS leg parses plain `0`. Canonicalize the
/// serialized form so the hash compares values, not signs
/// of zero. Only numeric-token contexts are rewritten.
fn canonicalize_negative_zero(ron: &str) -> String {
    ron.replace(": -0.0,", ": 0.0,")
        .replace("(-0.0,", "(0.0,")
        .replace(", -0.0,", ", 0.0,")
        .replace(", -0.0)", ", 0.0)")
        .replace("[-0.0,", "[0.0,")
        .replace(", -0.0]", ", 0.0]")
}

fn canonical_project_hash(project: &rm_core::Project) -> Result<String, CliError> {
    Ok(rm_core::sha256_hex(
        canonical_project_ron(project)?.as_bytes(),
    ))
}

fn scene_stats_json(project: &rm_core::Project) -> serde_json::Value {
    let stats = project.scene_stats(0);
    serde_json::json!({
        "nodes": project.nodes.len(),
        "tracks": project.tracks.len(),
        "textures": project.textures.len(),
        "expanded_nodes": stats.expanded_nodes,
        "renderable": stats.renderable_nodes,
        "triangles": stats.triangles_estimate,
        "draw_calls_estimate": stats.draw_calls_estimate,
        "by_kind": stats.by_kind,
    })
}

/// Cross-check proof: run the generated RMScript through a
/// session on a blank project; the resulting project hash and
/// scene stats must match the RON leg exactly.
pub(crate) fn verify_rms_leg(
    converted: &ConvertedScene,
    project_dir: &std::path::Path,
) -> Result<serde_json::Value, CliError> {
    let scratch = project_dir.join(".three-verify");
    let blank_dir = scratch.join("blank");
    std::fs::create_dir_all(&blank_dir)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", blank_dir.display())))?;
    let blank = "(format_version: 4, name: \"blank\", width: 640, height: 360, fps: 30, duration_frames: 90)";
    std::fs::write(blank_dir.join("project.ron"), blank)
        .map_err(|e| CliError::io(e.to_string()))?;
    let root =
        std::env::current_dir().map_err(|e| CliError::io(format!("cannot resolve cwd: {e}")))?;
    let mut config = rm_session::SessionConfig::new(root);
    config.audit_log = Some(scratch.join("audit.jsonl"));
    let mut manager =
        rm_session::SessionManager::new(config).map_err(|e| CliError::validation(e.to_string()))?;
    manager
        .dispatch(
            "project_open",
            &serde_json::json!({"path": blank_dir.display().to_string()}),
        )
        .map_err(|e| CliError::validation(e.to_string()))?;
    let outcome = manager
        .dispatch(
            "script_run",
            &serde_json::json!({"source": converted.rmscript, "dry_run": false}),
        )
        .map_err(|e| CliError::validation(format!("RMS leg failed in session: {e}")))?;
    manager
        .dispatch("project_save", &serde_json::json!({}))
        .map_err(|e| CliError::io(e.to_string()))?;
    let (rms_project, _) = load_project(&blank_dir)?;
    let ron_hash = canonical_project_hash(&converted.project)?;
    let rms_hash = canonical_project_hash(&rms_project)?;
    let ron_stats = scene_stats_json(&converted.project);
    let rms_stats = scene_stats_json(&rms_project);
    let hash_match = ron_hash == rms_hash;
    let stats_match = ron_stats == rms_stats;
    let mut diff = Vec::new();
    if !hash_match {
        // Name the first differing RON lines for diagnosis.
        let ron_text = canonical_project_ron(&converted.project).unwrap_or_default();
        let rms_text = canonical_project_ron(&rms_project).unwrap_or_default();
        let ron_lines: Vec<&str> = ron_text.lines().collect();
        let rms_lines: Vec<&str> = rms_text.lines().collect();
        for i in 0..ron_lines.len().max(rms_lines.len()) {
            let a = ron_lines.get(i).copied().unwrap_or("<missing>");
            let b = rms_lines.get(i).copied().unwrap_or("<missing>");
            if a != b {
                diff.push(format!("line {}: RON {a:?} vs RMS {b:?}", i + 1));
                if diff.len() >= 16 {
                    break;
                }
            }
        }
    }
    Ok(serde_json::json!({
        "ron_hash": ron_hash,
        "rms_hash": rms_hash,
        "hash_match": hash_match,
        "ron_stats": ron_stats,
        "rms_stats": rms_stats,
        "stats_match": stats_match,
        "edits_applied": outcome["edits_applied"],
        "diff": diff,
    }))
}

pub fn cmd_renderer(command: RendererCommand) -> Result<(), CliError> {
    match command {
        RendererCommand::Capabilities {
            force_fallback_adapter,
            adapter,
            backend,
        } => {
            let preference = AdapterPreference {
                force_fallback: force_fallback_adapter,
                name_contains: adapter,
                backend,
                power: None,
            };
            let candidates = enumerate_adapters(&preference).map_err(render_error)?;
            let renderer = Renderer::new_with_preference(preference).map_err(render_error)?;
            let report = renderer.capability_report();
            log_event(serde_json::json!({
                "event": "renderer.capabilities",
                "selected": report.selected,
                "limits": report.limits,
                "features": report.features,
                "tier": report.tier,
                "candidates": candidates,
                "feature_matrix": feature_matrix(),
            }));
            Ok(())
        }
        RendererCommand::Graph {
            project,
            frame,
            format,
            width,
            height,
        } => {
            let (loaded, _file) = load_project(&project)?;
            let graph = graph_for_project(
                &loaded,
                frame,
                width.unwrap_or(loaded.width),
                height.unwrap_or(loaded.height),
            )
            .map_err(|e| CliError::validation(e.to_string()))?;
            match format.as_str() {
                "text" => print!("{}", graph.to_text()),
                "json" => log_event(serde_json::json!({
                    "event": "renderer.graph",
                    "project": loaded.name,
                    "frame": frame,
                    "graph": graph,
                })),
                other => {
                    return Err(CliError::validation(format!(
                        "unknown graph format '{other}' (expected json|text)"
                    )))
                }
            }
            Ok(())
        }
        RendererCommand::Contract {
            backend,
            width,
            height,
            msaa,
            hdr,
            shadow_cascades,
            post,
            storage_buffers,
            tone_mapping,
        } => {
            let post_effects = match post.as_deref() {
                None => Vec::new(),
                Some(list) => list
                    .split(',')
                    .filter(|s| !s.trim().is_empty())
                    .map(|name| match name.trim() {
                        "bloom" => Ok(PostEffect::Bloom),
                        "depth_of_field" => Ok(PostEffect::DepthOfField),
                        "motion_blur" => Ok(PostEffect::MotionBlur),
                        "grading" => Ok(PostEffect::Grading),
                        "vignette" => Ok(PostEffect::Vignette),
                        other => Err(CliError::validation(format!(
                            "unknown post effect '{other}'"
                        ))),
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            };
            let contract = RendererContract {
                backend: BackendTier::parse(&backend).map_err(CliError::validation)?,
                width,
                height,
                msaa_samples: msaa,
                hdr,
                shadow_cascades,
                post: post_effects,
                premultiplied_alpha: false,
                storage_buffers,
                tone_mapping: ToneMapping::parse(&tone_mapping).map_err(CliError::validation)?,
            };
            contract
                .validate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "renderer.contract",
                "ok": true,
                "contract": contract,
            }));
            Ok(())
        }
        RendererCommand::Bench {
            force_fallback_adapter,
            output,
        } => {
            let report = run_bench(force_fallback_adapter).map_err(render_error)?;
            if let Some(path) = &output {
                let text = serde_json::to_string_pretty(&report)
                    .map_err(|e| CliError::io(e.to_string()))?;
                std::fs::write(path, text)
                    .map_err(|e| CliError::io(format!("cannot write {}: {e}", path.display())))?;
            }
            log_event(serde_json::json!({
                "event": "renderer.bench",
                "report": report,
            }));
            if report.cases.iter().all(|c| c.hash_stable) && report.parallel_hash_matches_sequential
            {
                Ok(())
            } else {
                Err(CliError::verify(
                    "frame hash instability detected in bench suite",
                ))
            }
        }
        RendererCommand::Parity {
            output,
            force_fallback_adapter,
            fox_asset,
        } => {
            std::fs::create_dir_all(&output)
                .map_err(|e| CliError::io(format!("cannot create {}: {e}", output.display())))?;
            let renderer = Renderer::new(force_fallback_adapter).map_err(render_error)?;
            let mut reports = Vec::new();
            for (name, frame, report) in render_parity_fixtures(&renderer).map_err(render_error)? {
                let path = output.join(format!("{name}.png"));
                frame.save_png(&path).map_err(render_error)?;
                reports.push(report);
            }
            if let Some(fox) = &fox_asset {
                let dir = fox.parent().unwrap_or(std::path::Path::new("."));
                let file_name = fox
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Fox.glb".into());
                let project = fox_parity_project(&file_name);
                let frame = render_fox_parity(&renderer, &project, dir).map_err(render_error)?;
                frame
                    .save_png(&output.join("animation-skinning.png"))
                    .map_err(render_error)?;
                reports.push(serde_json::json!({
                    "fixture": "animation-skinning",
                    "frame_hash": frame_hash(&frame),
                    "clip": "Survey",
                }));
            }
            // Product scene RMScript + Three.js JSON sources for
            // the acceptance comparison.
            let converted = convert_three_scene(&product_scene_three_json())
                .map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::write(output.join("product-scene.rms"), &converted.rmscript)
                .map_err(|e| CliError::io(e.to_string()))?;
            let report = serde_json::json!({
                "event": "renderer.parity",
                "adapter": renderer.adapter_info(),
                "fixtures": reports,
            });
            std::fs::write(
                output.join("parity-report.json"),
                serde_json::to_string_pretty(&report).map_err(|e| CliError::io(e.to_string()))?,
            )
            .map_err(|e| CliError::io(e.to_string()))?;
            log_event(report);
            Ok(())
        }
        RendererCommand::ThreeConvert {
            input,
            output,
            rmscript,
            report,
            verify,
        } => {
            let converted = convert_three_input(&input)?;
            let project_dir =
                write_converted(&converted, &output, rmscript.as_deref(), report.as_deref())?;
            let mut event = serde_json::json!({
                "event": "renderer.three_convert",
                "project": converted.project.name,
                "nodes": converted.project.nodes.len(),
                "output": output.display().to_string(),
                "rmscript": rmscript.as_ref().map(|p| p.display().to_string()),
                "report": converted.report.to_json(),
                "warnings": converted.warnings,
            });
            if verify {
                let verification = verify_rms_leg(&converted, &project_dir)?;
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
        RendererCommand::DeviceLossDrill {
            project,
            force_fallback_adapter,
        } => {
            let (loaded, file) = load_project(&project)?;
            let assets = LoadedAssets::load(&loaded, &project_dir(&file))
                .map_err(|e| CliError::validation(e.to_string()))?;
            let mut renderer = Renderer::new(force_fallback_adapter).map_err(render_error)?;
            let before = renderer
                .render_frame_with_assets(&loaded, &assets, 0, 320, 180)
                .map_err(render_error)?;
            let hash_before = frame_hash(&before);
            renderer.simulate_device_loss();
            let lost = renderer.render_frame_with_assets(&loaded, &assets, 0, 320, 180);
            let lost_code = match &lost {
                Err(error) => error.to_string(),
                Ok(_) => {
                    return Err(CliError::verify(
                        "render after simulated device loss unexpectedly succeeded",
                    ))
                }
            };
            renderer.restart().map_err(render_error)?;
            let after = renderer
                .render_frame_with_assets(&loaded, &assets, 0, 320, 180)
                .map_err(render_error)?;
            let hash_after = frame_hash(&after);
            log_event(serde_json::json!({
                "event": "renderer.device_loss_drill",
                "hash_before": hash_before,
                "hash_after": hash_after,
                "hash_match": hash_before == hash_after,
                "lost_error": lost_code,
                "adapter": renderer.adapter_info(),
            }));
            if hash_before == hash_after {
                Ok(())
            } else {
                Err(CliError::verify(
                    "frame hash changed across device-loss recovery",
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_zero_canonicalizes() {
        assert_eq!(
            canonicalize_negative_zero("(y: -0.0, p: (-0.0, 1.0), q: [0.0, -0.0])"),
            "(y: 0.0, p: (0.0, 1.0), q: [0.0, 0.0])"
        );
    }

    /// Every shipped Three.js fixture must dual-convert:
    /// RON leg and RMS-through-session leg hash/stat match.
    /// Runs in unit tests so a mismatch names its fixture
    /// and diff early instead of at the Wave 10 proof step.
    #[test]
    fn three_fixtures_dual_output_verify() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        // Collect every fixture failure so one CI round
        // names all mismatches, not just the first.
        let mut failures: Vec<String> = Vec::new();
        for fixture in [
            "product-scene.json",
            "animated-scene.json",
            "instanced-points-fog.json",
            "skinned-morph.json",
            "source-scene.js",
        ] {
            let converted =
                match convert_three_input(&root.join("examples/three").join(fixture)) {
                    Ok(converted) => converted,
                    Err(e) => {
                        failures.push(format!("{fixture} convert: {e:?}"));
                        continue;
                    }
                };
            let scratch = std::env::current_dir()
                .expect("cwd")
                .join("target/three-verify-test")
                .join(format!("{}-{}", std::process::id(), fixture));
            std::fs::create_dir_all(&scratch).expect("scratch");
            let verification = verify_rms_leg(&converted, &scratch);
            let _ = std::fs::remove_dir_all(&scratch);
            match verification {
                Ok(v) if v["hash_match"] == true && v["stats_match"] == true => {}
                Ok(v) => failures.push(format!("{fixture} mismatch: {v}")),
                Err(e) => failures.push(format!("{fixture} verify: {e:?}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
