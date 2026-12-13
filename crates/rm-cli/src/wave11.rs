//! Wave 11 CLI surfaces: material presets/inspect/validate,
//! thumbnails and pass outputs through the real engine, A/B
//! frame comparison, LUT/graph/shader validation, Kelvin
//! conversion, render metrics. JSON-per-line output; exit 2
//! validation, 3 render/GPU, 4 I/O.

use std::path::PathBuf;

use clap::Subcommand;
use rm_core::materials::{
    compare_frames_threshold, kelvin_to_rgb, light_mixer_entries, parse_cube_lut, resolve_material,
    resolve_post_stack, validate_look_and_lights, validate_wgsl, DebugView, EnvironmentPreset,
    LightingPreset, MaterialGraph, MaterialPreset,
};
use rm_render::{LoadedAssets, Renderer};

use crate::{load_project, log_event, project_dir, CliError};

#[derive(Subcommand)]
pub enum MaterialCommand {
    /// Built-in material/lighting/environment presets, debug
    /// views and pass outputs with full definitions.
    Presets,
    /// Inspect a preset or one object's resolved material.
    Inspect {
        /// Preset name (metal, glass, ...).
        #[arg(long)]
        preset: Option<String>,
        /// Project path (with --object).
        #[arg(long)]
        project: Option<PathBuf>,
        /// Object id inside the project.
        #[arg(long)]
        object: Option<String>,
    },
    /// Validate a project's materials/textures/instances/
    /// look/lights with typed error codes.
    Validate { project: PathBuf },
    /// Render a material thumbnail PNG through the real engine.
    Thumbnail {
        #[arg(long)]
        preset: Option<String>,
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long)]
        object: Option<String>,
        #[arg(long, default_value_t = 256)]
        size: u32,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        force_fallback_adapter: bool,
    },
    /// Render beauty/depth/normals/alpha/shadow/object-id/
    /// velocity pass PNGs for one frame.
    Passes {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        output_dir: PathBuf,
        #[arg(long)]
        force_fallback_adapter: bool,
    },
    /// A/B comparison of two PNG frames (mean/max diff,
    /// changed pixels, PSNR).
    Compare {
        a: PathBuf,
        b: PathBuf,
        #[arg(long, default_value_t = 0)]
        threshold: u8,
    },
    /// Validate a .cube LUT file (strict size/row/range rules).
    LutValidate { file: PathBuf },
    /// Compile a material graph JSON file to IR + WGSL and
    /// validate the generated WGSL.
    GraphCompile { file: PathBuf },
    /// Validate a WGSL source file (structural diagnostics
    /// with line/column; full type checking is wgpu/naga).
    ShaderValidate { file: PathBuf },
    /// Convert color temperature Kelvin -> linear RGB.
    Kelvin { kelvin: f32 },
    /// Render one frame and report diagnostics/metrics
    /// (shader variants, overdraw estimate, shadow draws).
    Metrics {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        force_fallback_adapter: bool,
    },
}

fn material_error(error: rm_core::materials::MaterialError) -> CliError {
    CliError::validation(format!("[{}] {}", error.code, error.message))
}

fn render_error(error: rm_render::RenderError) -> CliError {
    CliError::render(error.to_string())
}

pub fn cmd_material(command: MaterialCommand) -> Result<(), CliError> {
    match command {
        MaterialCommand::Presets => {
            log_event(serde_json::json!({
                "event": "material.presets",
                "schema_version": rm_core::MATERIAL_SCHEMA_VERSION,
                "presets": MaterialPreset::all().iter().map(|preset| serde_json::json!({
                    "name": preset.as_str(),
                    "material": preset.material(),
                })).collect::<Vec<_>>(),
                "lighting_presets": LightingPreset::all().iter().map(|preset| serde_json::json!({
                    "name": preset.as_str(),
                    "lights": preset.lights(),
                })).collect::<Vec<_>>(),
                "environment_presets": EnvironmentPreset::all().iter().map(|p| p.as_str()).collect::<Vec<_>>(),
                "debug_views": DebugView::all().iter().map(|d| d.as_str()).collect::<Vec<_>>(),
                "pass_outputs": DebugView::pass_outputs().iter().map(|d| d.as_str()).collect::<Vec<_>>(),
            }));
            Ok(())
        }
        MaterialCommand::Inspect {
            preset,
            project,
            object,
        } => {
            if let Some(name) = preset {
                let preset = MaterialPreset::parse(&name).map_err(material_error)?;
                log_event(serde_json::json!({
                    "event": "material.inspect",
                    "source": format!("preset:{name}"),
                    "material": preset.material(),
                }));
                return Ok(());
            }
            let project_path = project.ok_or_else(|| {
                CliError::validation("inspect needs --preset or --project with --object")
            })?;
            let object_id = object
                .ok_or_else(|| CliError::validation("inspect with --project needs --object"))?;
            let (loaded, _file) = load_project(&project_path)?;
            let found = loaded
                .objects
                .iter()
                .find(|o| o.id == object_id)
                .ok_or_else(|| CliError::validation(format!("unknown object '{object_id}'")))?;
            let resolved = resolve_material(
                &found.material,
                found.material_instance.as_deref(),
                &loaded.materials,
                &loaded.material_instances,
                &format!("object '{object_id}'"),
            )
            .map_err(material_error)?;
            log_event(serde_json::json!({
                "event": "material.inspect",
                "source": format!("object:{object_id}"),
                "material_instance": found.material_instance,
                "material": resolved,
                "advanced_features": resolved.advanced_features(),
            }));
            Ok(())
        }
        MaterialCommand::Validate { project } => {
            let (loaded, _file) = load_project(&project)?;
            let mut errors = Vec::new();
            if let Err(e) = loaded.validate() {
                errors.push(serde_json::json!({
                    "code": "project_invalid", "message": e.to_string()
                }));
            }
            if let Err(e) = validate_look_and_lights(&loaded.look, &loaded.lights, false, false) {
                errors.push(serde_json::json!({"code": e.code, "message": e.message}));
            }
            let valid = errors.is_empty();
            log_event(serde_json::json!({
                "event": "material.validate",
                "project": loaded.name,
                "valid": valid,
                "errors": errors,
                "schema_version": rm_core::MATERIAL_SCHEMA_VERSION,
                "counts": {
                    "textures": loaded.textures.len(),
                    "materials": loaded.materials.len(),
                    "instances": loaded.material_instances.len(),
                    "area_lights": loaded.lights.area.len(),
                    "light_probes": loaded.look.light_probes.len(),
                },
                "light_mixer": light_mixer_entries(&loaded.lights),
                "post_stack_resolved": resolve_post_stack(&loaded.look.post_stack)
                    .map(|order| order.iter().map(|e| e.as_str()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            }));
            if valid {
                Ok(())
            } else {
                Err(CliError::validation("visual validation failed"))
            }
        }
        MaterialCommand::Thumbnail {
            preset,
            project,
            object,
            size,
            output,
            force_fallback_adapter,
        } => {
            let material = if let Some(name) = preset {
                MaterialPreset::parse(&name)
                    .map_err(material_error)?
                    .material()
            } else {
                let project_path = project.ok_or_else(|| {
                    CliError::validation("thumbnail needs --preset or --project with --object")
                })?;
                let object_id = object.ok_or_else(|| {
                    CliError::validation("thumbnail with --project needs --object")
                })?;
                let (loaded, _file) = load_project(&project_path)?;
                let found = loaded
                    .objects
                    .iter()
                    .find(|o| o.id == object_id)
                    .ok_or_else(|| CliError::validation(format!("unknown object '{object_id}'")))?;
                resolve_material(
                    &found.material,
                    found.material_instance.as_deref(),
                    &loaded.materials,
                    &loaded.material_instances,
                    &format!("object '{object_id}'"),
                )
                .map_err(material_error)?
            };
            let renderer = Renderer::new(force_fallback_adapter).map_err(render_error)?;
            let frame = rm_render::render_material_thumbnail(&renderer, &material, size)
                .map_err(render_error)?;
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        CliError::io(format!("cannot create {}: {e}", parent.display()))
                    })?;
                }
            }
            frame
                .save_png(&output)
                .map_err(|e| CliError::io(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "material.thumbnail",
                "output": output.display().to_string(),
                "width": frame.width,
                "height": frame.height,
                "hash": rm_render::frame_hash(&frame),
                "adapter": renderer.capability_report().selected,
                "diagnostics": renderer.last_diagnostics(),
            }));
            Ok(())
        }
        MaterialCommand::Passes {
            project,
            frame,
            width,
            height,
            output_dir,
            force_fallback_adapter,
        } => {
            let (loaded, file) = load_project(&project)?;
            std::fs::create_dir_all(&output_dir).map_err(|e| {
                CliError::io(format!("cannot create {}: {e}", output_dir.display()))
            })?;
            let renderer = Renderer::new(force_fallback_adapter).map_err(render_error)?;
            let assets = LoadedAssets::load(&loaded, &project_dir(&file))
                .map_err(|e| CliError::validation(e.to_string()))?;
            let width = width.unwrap_or(loaded.width);
            let height = height.unwrap_or(loaded.height);
            let mut outputs = Vec::new();
            for view in DebugView::pass_outputs() {
                let mut variant = loaded.clone();
                variant.look.debug_view = view;
                let rendered = renderer
                    .render_frame_with_assets(&variant, &assets, frame, width, height)
                    .map_err(render_error)?;
                let path = output_dir.join(format!("pass-{}.png", view.as_str()));
                rendered
                    .save_png(&path)
                    .map_err(|e| CliError::io(e.to_string()))?;
                outputs.push(serde_json::json!({
                    "pass": view.as_str(),
                    "path": path.display().to_string(),
                    "hash": rm_render::frame_hash(&rendered),
                }));
            }
            log_event(serde_json::json!({
                "event": "material.passes",
                "project": loaded.name,
                "frame": frame,
                "outputs": outputs,
                "adapter": renderer.capability_report().selected,
            }));
            Ok(())
        }
        MaterialCommand::Compare { a, b, threshold } => {
            let load = |path: &PathBuf| -> Result<(u32, u32, Vec<u8>), CliError> {
                let image = image::open(path)
                    .map_err(|e| CliError::io(format!("cannot open {}: {e}", path.display())))?
                    .to_rgba8();
                let (w, h) = image.dimensions();
                Ok((w, h, image.into_raw()))
            };
            let (aw, ah, a_pixels) = load(&a)?;
            let (bw, bh, b_pixels) = load(&b)?;
            if (aw, ah) != (bw, bh) {
                return Err(CliError::validation(format!(
                    "frame sizes differ: {aw}x{ah} vs {bw}x{bh}"
                )));
            }
            let comparison = compare_frames_threshold(&a_pixels, &b_pixels, aw, ah, threshold)
                .map_err(material_error)?;
            log_event(serde_json::json!({
                "event": "material.compare",
                "a": a.display().to_string(),
                "b": b.display().to_string(),
                "comparison": comparison,
            }));
            Ok(())
        }
        MaterialCommand::LutValidate { file } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))?;
            let lut = parse_cube_lut(&text).map_err(material_error)?;
            log_event(serde_json::json!({
                "event": "material.lut_validate",
                "file": file.display().to_string(),
                "valid": true,
                "size": lut.size,
                "title": lut.title,
            }));
            Ok(())
        }
        MaterialCommand::GraphCompile { file } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))?;
            let graph: MaterialGraph = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid material graph: {e}")))?;
            let compiled = graph.compile().map_err(material_error)?;
            // Generated graph WGSL is a library function, not a
            // shader module: the missing-entry-point diagnostic
            // does not apply.
            let diagnostics: Vec<_> = validate_wgsl(&compiled.wgsl)
                .into_iter()
                .filter(|d| d.code != "shader_missing_entry_point")
                .collect();
            log_event(serde_json::json!({
                "event": "material.graph_compile",
                "file": file.display().to_string(),
                "compiled": compiled,
                "wgsl_diagnostics": diagnostics,
            }));
            Ok(())
        }
        MaterialCommand::ShaderValidate { file } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| CliError::io(format!("cannot read {}: {e}", file.display())))?;
            let diagnostics = validate_wgsl(&text);
            let valid = diagnostics.is_empty();
            log_event(serde_json::json!({
                "event": "material.shader_validate",
                "file": file.display().to_string(),
                "valid": valid,
                "diagnostics": diagnostics,
            }));
            if valid {
                Ok(())
            } else {
                Err(CliError::validation("WGSL validation failed"))
            }
        }
        MaterialCommand::Kelvin { kelvin } => {
            let rgb = kelvin_to_rgb(kelvin).map_err(material_error)?;
            log_event(serde_json::json!({
                "event": "material.kelvin",
                "kelvin": kelvin,
                "linear_rgb": rgb,
            }));
            Ok(())
        }
        MaterialCommand::Metrics {
            project,
            frame,
            width,
            height,
            force_fallback_adapter,
        } => {
            let (loaded, file) = load_project(&project)?;
            let renderer = Renderer::new(force_fallback_adapter).map_err(render_error)?;
            let assets = LoadedAssets::load(&loaded, &project_dir(&file))
                .map_err(|e| CliError::validation(e.to_string()))?;
            let rendered = renderer
                .render_frame_with_assets(
                    &loaded,
                    &assets,
                    frame,
                    width.unwrap_or(loaded.width),
                    height.unwrap_or(loaded.height),
                )
                .map_err(render_error)?;
            log_event(serde_json::json!({
                "event": "material.metrics",
                "project": loaded.name,
                "frame": frame,
                "hash": rm_render::frame_hash(&rendered),
                "adapter": renderer.capability_report().selected,
                "diagnostics": renderer.last_diagnostics(),
            }));
            Ok(())
        }
    }
}
