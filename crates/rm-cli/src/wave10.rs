//! Wave 10 CLI surfaces: renderer capabilities, render graph,
//! contract check, benchmarks, Three.js parity fixtures and
//! migration bridge. JSON-per-line output like the rest of the
//! CLI; exit 2 validation, 3 render/GPU, 4 I/O.

use std::path::PathBuf;

use clap::Subcommand;
use rm_core::render_graph::{
    feature_matrix, graph_for_project, AdapterPreference, BackendTier, PostEffect, RendererContract,
};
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
    /// Convert a Three.js scene JSON (documented subset) into a
    /// RustMotion project directory + RMScript.
    ThreeConvert {
        input: PathBuf,
        /// Output project directory (created).
        #[arg(long)]
        output: PathBuf,
        /// Also write the equivalent RMScript here.
        #[arg(long)]
        rmscript: Option<PathBuf>,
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
        } => {
            let text = std::fs::read_to_string(&input)
                .map_err(|e| CliError::io(format!("cannot read {}: {e}", input.display())))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid JSON: {e}")))?;
            let converted =
                convert_three_scene(&value).map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::create_dir_all(&output)
                .map_err(|e| CliError::io(format!("cannot create {}: {e}", output.display())))?;
            let ron = converted
                .project
                .to_ron()
                .map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::write(output.join("project.ron"), ron)
                .map_err(|e| CliError::io(e.to_string()))?;
            if let Some(path) = &rmscript {
                std::fs::write(path, &converted.rmscript)
                    .map_err(|e| CliError::io(e.to_string()))?;
            }
            log_event(serde_json::json!({
                "event": "renderer.three_convert",
                "project": converted.project.name,
                "nodes": converted.project.nodes.len(),
                "output": output.display().to_string(),
                "warnings": converted.warnings,
            }));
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
