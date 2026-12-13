//! Wave 18 CLI: `rustmotion asset` inspect/validate/import/
//! convert/export/import-scene/deps/licenses/preflight/usage/
//! relink/replace/pack/unpack/thumbnail/proxy/remote/matrix.
//! JSON-per-line; exit 2 validation, 4 io.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use rm_core::assets::{
    asset_reports, credits_manifest, credits_markdown, derivative_policy, detect_format,
    execute_import, fetch_remote, font_subset_plan, interchange_matrix, interchange_to_project,
    pack_project, parse_scene_bytes, parse_wav, plan_import, probe_asset, process_audio_import,
    project_to_interchange, proxy_mesh, relink_candidates, unpack_project, validate_interchange,
    verify_round_trip_format, write_glb, write_gltf_json, write_ktx2_rgba, write_obj,
    write_stl_binary, write_usda, write_wav, AssetError, ImportOptions, WavData,
};
use serde_json::json;

use crate::{load_project, log_event, project_dir, CliError};

#[derive(Subcommand)]
pub enum AssetCommand {
    /// Probe one asset file (format/kind/support/hash/metadata).
    Inspect { file: PathBuf },
    /// Validate an asset file or a project's assets (preflight).
    Validate { path: PathBuf },
    /// Import files into a project (staged plan + execute;
    /// --dry-run prints the plan only).
    Import {
        project: PathBuf,
        files: Vec<PathBuf>,
        #[arg(long)]
        author: Option<String>,
        #[arg(long)]
        license: Option<String>,
        #[arg(long)]
        attribution: Option<String>,
        #[arg(long)]
        resolve_conflicts: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Convert a scene file between glb/gltf/obj/usda/stl.
    Convert {
        input: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        to: Option<String>,
    },
    /// Export a project scene to glb/obj/usda (verified).
    Export {
        project: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "glb")]
        format: String,
    },
    /// Import a scene file as a new renderable project.
    ImportScene {
        input: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        license: Option<String>,
    },
    /// Dependency graph + missing/modified report.
    Deps { project: PathBuf },
    /// Credits manifest grouped by license (--markdown).
    Licenses {
        project: PathBuf,
        #[arg(long)]
        markdown: bool,
    },
    /// Missing/broken-reference preflight (exit 2 on failure).
    Preflight { project: PathBuf },
    /// Usage report incl. unreferenced assets.
    Usage { project: PathBuf },
    /// Ranked relink candidates for a missing asset.
    Relink {
        project: PathBuf,
        #[arg(long)]
        asset: String,
        #[arg(long)]
        search: PathBuf,
        #[arg(long)]
        apply: bool,
    },
    /// Replace an asset file in place (revision bump).
    Replace {
        project: PathBuf,
        #[arg(long)]
        asset: String,
        #[arg(long)]
        with: PathBuf,
    },
    /// Pack a project into a deterministic package archive.
    Pack {
        project: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    /// Unpack a project package (traversal/bomb protected).
    Unpack {
        archive: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    /// Generate a thumbnail PNG (image resize, mesh stats card
    /// data, audio waveform, font coverage summary).
    Thumbnail {
        file: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 256)]
        size: u32,
    },
    /// Generate a proxy: low-res mesh (GLB), texture
    /// derivative (KTX2/PNG/WebP by policy), normalized WAV.
    Proxy {
        file: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "low-resource")]
        target: String,
    },
    /// Fetch a remote asset (file:// or http://) with
    /// checksum verification into a project.
    Remote {
        url: String,
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        sha256: Option<String>,
        #[arg(long)]
        name: Option<String>,
    },
    /// Interchange matrix (format x feature x fidelity).
    Matrix,
    /// Font subset plan for a text sample (honest: plan only).
    FontSubset {
        file: PathBuf,
        #[arg(long, default_value = "আমি স্কুলে যাচ্ছি")]
        text: String,
    },
}

fn err(e: AssetError) -> CliError {
    CliError::validation(format!("{}: {e}", e.code()))
}

fn read(path: &Path) -> Result<Vec<u8>, CliError> {
    std::fs::read(path).map_err(|e| CliError::io(format!("{}: {e}", path.display())))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), CliError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CliError::io(format!("{}: {e}", parent.display())))?;
        }
    }
    std::fs::write(path, bytes).map_err(|e| CliError::io(format!("{}: {e}", path.display())))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn save_project(project: &rm_core::Project, dir: &Path) -> Result<(), CliError> {
    let ron = project
        .to_ron()
        .map_err(|e| CliError::validation(e.to_string()))?;
    write(&dir.join("project.ron"), ron.as_bytes())
}

pub fn cmd_asset(command: AssetCommand) -> Result<(), CliError> {
    match command {
        AssetCommand::Inspect { file } => {
            let bytes = read(&file)?;
            let mut report = probe_asset(&file_name(&file), &bytes);
            // Audio decode proof through symphonia for
            // compressed formats (mp3/ogg/flac).
            let format = report["format"].as_str().unwrap_or_default().to_string();
            if matches!(format.as_str(), "mp3" | "ogg" | "flac" | "wav") {
                match rm_audio::decode_file(&file) {
                    Ok(decoded) => {
                        report["decode"] = json!({
                            "ok": true,
                            "sample_rate": decoded.sample_rate,
                            "channels": decoded.channels,
                            "frames": decoded.frames(),
                            "duration_seconds": decoded.duration_seconds(),
                        });
                    }
                    Err(e) => {
                        report["decode"] = json!({ "ok": false, "error": e.to_string() });
                    }
                }
            }
            log_event(json!({ "event": "asset.inspect", "report": report }));
        }
        AssetCommand::Validate { path } => {
            if path.is_dir() || path.extension().is_some_and(|e| e == "ron") {
                let (project, file) = load_project(&path)?;
                let reports = asset_reports(&project, &project_dir(&file));
                let pass = reports["preflight_pass"].as_bool().unwrap_or(false);
                log_event(json!({
                    "event": "asset.validate",
                    "kind": "project",
                    "pass": pass,
                    "reports": reports,
                }));
                if !pass {
                    return Err(CliError::validation(
                        "project asset preflight failed (missing/modified)",
                    ));
                }
            } else {
                let bytes = read(&path)?;
                let report = probe_asset(&file_name(&path), &bytes);
                let support = report["support"].as_str().unwrap_or("unknown");
                log_event(json!({
                    "event": "asset.validate",
                    "kind": "file",
                    "pass": support == "full" || support == "subset",
                    "report": report,
                }));
                if support == "typed_unsupported" || support == "unknown" {
                    return Err(CliError::validation(format!(
                        "asset format {} is {support}",
                        report["format"]
                    )));
                }
            }
        }
        AssetCommand::Import {
            project,
            files,
            author,
            license,
            attribution,
            resolve_conflicts,
            dry_run,
        } => {
            let (mut model, file) = load_project(&project)?;
            let dir = project_dir(&file);
            let plan = plan_import(&dir, &files, &model.assets).map_err(err)?;
            if dry_run {
                log_event(json!({ "event": "asset.import_plan", "plan": plan }));
                return Ok(());
            }
            let options = ImportOptions {
                author: author.unwrap_or_default(),
                license: license.unwrap_or_default(),
                attribution: attribution.unwrap_or_default(),
                resolve_conflicts,
                ..Default::default()
            };
            let (imported, report) = execute_import(&dir, &plan, &options).map_err(err)?;
            for asset in &imported {
                model.assets.retain(|a| a.path != asset.path);
                model.assets.push(asset.clone());
            }
            if !imported.is_empty() {
                save_project(&model, &dir)?;
            }
            log_event(json!({
                "event": "asset.import",
                "plan_counts": plan.counts,
                "imported": imported.iter().map(|a| a.path.clone()).collect::<Vec<_>>(),
                "report": report,
            }));
        }
        AssetCommand::Convert { input, output, to } => {
            let bytes = read(&input)?;
            let scene = parse_scene_bytes(&file_name(&input), &bytes).map_err(err)?;
            let (errors, warnings) = validate_interchange(&scene);
            if !errors.is_empty() {
                return Err(CliError::validation(format!(
                    "scene validation: {}",
                    errors.join("; ")
                )));
            }
            let format = to.unwrap_or_else(|| {
                output
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_else(|| "glb".into())
            });
            let out_bytes: Vec<u8> = match format.as_str() {
                "glb" => write_glb(&scene).map_err(err)?,
                "gltf" => write_gltf_json(&scene).map_err(err)?.into_bytes(),
                "obj" => {
                    let (obj, mtl) = write_obj(&scene);
                    write(&output.with_extension("mtl"), mtl.as_bytes())?;
                    obj.into_bytes()
                }
                "usda" | "usd" => write_usda(&scene).into_bytes(),
                "stl" => write_stl_binary(&scene),
                other => {
                    return Err(CliError::validation(format!(
                        "convert target '{other}' (glb|gltf|obj|usda|stl)"
                    )))
                }
            };
            write(&output, &out_bytes)?;
            let verification = match parse_scene_bytes(&file_name(&output), &out_bytes) {
                Ok(back) => verify_round_trip_format(&scene, &back, &format),
                Err(e) => json!({ "verified": false, "error": e.to_string() }),
            };
            log_event(json!({
                "event": "asset.convert",
                "input": input.display().to_string(),
                "output": output.display().to_string(),
                "format": format,
                "bytes": out_bytes.len(),
                "stats": scene.stats(),
                "warnings": warnings,
                "verification": verification,
            }));
        }
        AssetCommand::Export {
            project,
            output,
            format,
        } => {
            let (model, _file) = load_project(&project)?;
            let scene = project_to_interchange(&model);
            let out_bytes: Vec<u8> = match format.as_str() {
                "glb" => write_glb(&scene).map_err(err)?,
                "gltf" => write_gltf_json(&scene).map_err(err)?.into_bytes(),
                "obj" => {
                    let (obj, mtl) = write_obj(&scene);
                    write(&output.with_extension("mtl"), mtl.as_bytes())?;
                    obj.into_bytes()
                }
                "usda" | "usd" => write_usda(&scene).into_bytes(),
                other => {
                    return Err(CliError::validation(format!(
                        "export format '{other}' (glb|gltf|obj|usda)"
                    )))
                }
            };
            write(&output, &out_bytes)?;
            let verification = match parse_scene_bytes(&file_name(&output), &out_bytes) {
                Ok(back) => verify_round_trip_format(&scene, &back, &format),
                Err(e) => json!({ "verified": false, "error": e.to_string() }),
            };
            log_event(json!({
                "event": "asset.export",
                "output": output.display().to_string(),
                "format": format,
                "bytes": out_bytes.len(),
                "stats": scene.stats(),
                "warnings": scene.warnings,
                "verification": verification,
            }));
        }
        AssetCommand::ImportScene {
            input,
            output,
            name,
            license,
        } => {
            let bytes = read(&input)?;
            let scene = parse_scene_bytes(&file_name(&input), &bytes).map_err(err)?;
            let (errors, warnings) = validate_interchange(&scene);
            if !errors.is_empty() {
                return Err(CliError::validation(format!(
                    "scene validation: {}",
                    errors.join("; ")
                )));
            }
            let project_name = name.unwrap_or_else(|| {
                input
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "imported".into())
            });
            let (model, glb) = interchange_to_project(
                &scene,
                &project_name,
                &file_name(&input),
                license.as_deref().unwrap_or_default(),
            )
            .map_err(err)?;
            write(&output.join("assets/scene.glb"), &glb)?;
            save_project(&model, &output)?;
            log_event(json!({
                "event": "asset.import_scene",
                "project": output.display().to_string(),
                "stats": scene.stats(),
                "warnings": warnings,
            }));
        }
        AssetCommand::Deps { project } => {
            let (model, file) = load_project(&project)?;
            log_event(json!({
                "event": "asset.deps",
                "reports": asset_reports(&model, &project_dir(&file)),
            }));
        }
        AssetCommand::Licenses { project, markdown } => {
            let (model, _file) = load_project(&project)?;
            let manifest = credits_manifest(&model);
            if markdown {
                print!("{}", credits_markdown(&manifest));
            } else {
                log_event(json!({ "event": "asset.licenses", "manifest": manifest }));
            }
        }
        AssetCommand::Preflight { project } => {
            let (model, file) = load_project(&project)?;
            let reports = asset_reports(&model, &project_dir(&file));
            let pass = reports["preflight_pass"].as_bool().unwrap_or(false);
            log_event(json!({
                "event": "asset.preflight",
                "pass": pass,
                "missing": reports["missing"],
                "modified": reports["modified"],
            }));
            if !pass {
                return Err(CliError::validation("asset preflight failed"));
            }
        }
        AssetCommand::Usage { project } => {
            let (model, file) = load_project(&project)?;
            let reports = asset_reports(&model, &project_dir(&file));
            log_event(json!({
                "event": "asset.usage",
                "inventory": reports["inventory"],
                "ok": reports["ok"],
                "unreferenced": reports["unreferenced"],
                "dependencies": reports["dependencies"],
            }));
        }
        AssetCommand::Relink {
            project,
            asset,
            search,
            apply,
        } => {
            let (mut model, file) = load_project(&project)?;
            let dir = project_dir(&file);
            let missing = model
                .assets
                .iter()
                .find(|a| a.path == asset)
                .cloned()
                .ok_or_else(|| CliError::validation(format!("asset '{asset}' not in inventory")))?;
            let candidates = relink_candidates(&missing, &[search]);
            let mut applied = None;
            if apply {
                if let Some((path, score, _reason)) = candidates.first() {
                    let bytes = read(path)?;
                    write(&dir.join(&asset), &bytes)?;
                    let hash = rm_core::sha256_hex(&bytes);
                    if let Some(entry) = model.assets.iter_mut().find(|a| a.path == asset) {
                        entry.sha256 = Some(hash.clone());
                    }
                    save_project(&model, &dir)?;
                    applied = Some(json!({
                        "from": path.display().to_string(),
                        "score": score,
                        "sha256": hash,
                    }));
                }
            }
            log_event(json!({
                "event": "asset.relink",
                "asset": asset,
                "candidates": candidates.iter().map(|(p, s, r)| json!({
                    "path": p.display().to_string(), "score": s, "reason": r,
                })).collect::<Vec<_>>(),
                "applied": applied,
            }));
        }
        AssetCommand::Replace {
            project,
            asset,
            with,
        } => {
            let (mut model, file) = load_project(&project)?;
            let dir = project_dir(&file);
            let bytes = read(&with)?;
            let probe = probe_asset(&file_name(&with), &bytes);
            if probe["support"] == "typed_unsupported" {
                return Err(CliError::validation(format!(
                    "replacement format {} unsupported",
                    probe["format"]
                )));
            }
            write(&dir.join(&asset), &bytes)?;
            let hash = rm_core::sha256_hex(&bytes);
            if let Some(entry) = model.assets.iter_mut().find(|a| a.path == asset) {
                entry.sha256 = Some(hash.clone());
                if let Some(meta) = &mut entry.metadata {
                    meta.sha256 = Some(hash.clone());
                    meta.bytes = bytes.len() as u64;
                    meta.revision += 1;
                    meta.provenance.push(rm_core::assets::ProvenanceRecord {
                        action: "transformed".into(),
                        source: format!("replaced from {}", with.display()),
                        tool: "rustmotion asset replace".into(),
                        detail: format!("sha256 {hash}"),
                        at: String::new(),
                    });
                }
            }
            save_project(&model, &dir)?;
            log_event(json!({
                "event": "asset.replace",
                "asset": asset,
                "sha256": hash,
                "probe": probe,
            }));
        }
        AssetCommand::Pack { project, output } => {
            let (_model, file) = load_project(&project)?;
            let (archive, manifest) = pack_project(&project_dir(&file)).map_err(err)?;
            write(&output, &archive)?;
            log_event(json!({
                "event": "asset.pack",
                "output": output.display().to_string(),
                "bytes": archive.len(),
                "manifest": manifest,
            }));
        }
        AssetCommand::Unpack { archive, output } => {
            let bytes = read(&archive)?;
            let report = unpack_project(&bytes, &output).map_err(err)?;
            log_event(json!({ "event": "asset.unpack", "report": report }));
        }
        AssetCommand::Thumbnail { file, output, size } => {
            let bytes = read(&file)?;
            let format = detect_format(&file_name(&file), &bytes);
            let kind = rm_core::assets::kind_for_format(&format);
            let mut meta = json!({ "format": format, "kind": kind.as_str() });
            match kind {
                rm_core::assets::AssetKind::Image => {
                    let img = image::load_from_memory(&bytes)
                        .map_err(|e| CliError::validation(format!("image decode: {e}")))?;
                    let thumb = img.thumbnail(size, size);
                    thumb
                        .save(&output)
                        .map_err(|e| CliError::io(format!("thumbnail save: {e}")))?;
                    meta["width"] = json!(thumb.width());
                    meta["height"] = json!(thumb.height());
                }
                rm_core::assets::AssetKind::Audio => {
                    // Waveform thumbnail: peak bars on dark bg.
                    let decoded = rm_audio::decode_file(&file)
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    let (w, h) = (size.max(32), (size / 2).max(16));
                    let mut img =
                        image::RgbaImage::from_pixel(w, h, image::Rgba([16, 20, 28, 255]));
                    let frames = decoded.frames().max(1);
                    for x in 0..w {
                        let start = (x as usize * frames) / w as usize;
                        let end = (((x + 1) as usize * frames) / w as usize).max(start + 1);
                        let mut peak = 0.0f32;
                        for f in start..end.min(frames) {
                            for c in 0..decoded.channels {
                                peak = peak.max(decoded.samples[f * decoded.channels + c].abs());
                            }
                        }
                        let bar = (peak * (h as f32 / 2.0)) as u32;
                        for y in 0..bar {
                            img.put_pixel(
                                x,
                                h / 2 - 1 - y.min(h / 2 - 1),
                                image::Rgba([90, 200, 140, 255]),
                            );
                            img.put_pixel(
                                x,
                                h / 2 + y.min(h / 2 - 1),
                                image::Rgba([90, 200, 140, 255]),
                            );
                        }
                    }
                    img.save(&output)
                        .map_err(|e| CliError::io(format!("thumbnail save: {e}")))?;
                    meta["waveform"] = json!(true);
                }
                _ => {
                    // Deterministic color-card thumbnail from the
                    // content hash (mesh/font/scene placeholder
                    // with real stats in the JSON report).
                    let hash = rm_core::sha256_hex(&bytes);
                    let seed = u32::from_str_radix(&hash[..8], 16).unwrap_or(0);
                    let color =
                        image::Rgba([(seed >> 16) as u8, (seed >> 8) as u8, seed as u8, 255]);
                    let img = image::RgbaImage::from_pixel(size, size, color);
                    img.save(&output)
                        .map_err(|e| CliError::io(format!("thumbnail save: {e}")))?;
                    meta["probe"] = probe_asset(&file_name(&file), &bytes);
                    meta["note"] =
                        json!("hash color-card; render stills via preview for mesh thumbnails");
                }
            }
            log_event(json!({
                "event": "asset.thumbnail",
                "output": output.display().to_string(),
                "meta": meta,
            }));
        }
        AssetCommand::Proxy {
            file,
            output,
            target,
        } => {
            let bytes = read(&file)?;
            let format = detect_format(&file_name(&file), &bytes);
            let kind = rm_core::assets::kind_for_format(&format);
            let policy = derivative_policy(&target);
            let mut meta = json!({ "format": format, "policy": policy });
            match kind {
                rm_core::assets::AssetKind::Model | rm_core::assets::AssetKind::Scene => {
                    let mut scene = parse_scene_bytes(&file_name(&file), &bytes).map_err(err)?;
                    let before: usize = scene.meshes.iter().map(|m| m.positions.len()).sum();
                    for mesh in &mut scene.meshes {
                        *mesh = proxy_mesh(mesh, 0.25);
                    }
                    let after: usize = scene.meshes.iter().map(|m| m.positions.len()).sum();
                    let glb = write_glb(&scene).map_err(err)?;
                    write(&output, &glb)?;
                    meta["vertices_before"] = json!(before);
                    meta["vertices_after"] = json!(after);
                }
                rm_core::assets::AssetKind::Image => {
                    let img = image::load_from_memory(&bytes)
                        .map_err(|e| CliError::validation(format!("image decode: {e}")))?;
                    let max_dim = policy.max_dimension;
                    let resized = if img.width() > max_dim || img.height() > max_dim {
                        img.thumbnail(max_dim, max_dim)
                    } else {
                        img
                    };
                    let rgba = resized.to_rgba8();
                    if output.extension().is_some_and(|e| e == "ktx2") {
                        let ktx2 = write_ktx2_rgba(
                            rgba.as_raw(),
                            rgba.width(),
                            rgba.height(),
                            policy.color_space == "srgb",
                        );
                        write(&output, &ktx2)?;
                        meta["ktx2_bytes"] = json!(ktx2.len());
                    } else {
                        resized
                            .save(&output)
                            .map_err(|e| CliError::io(format!("proxy save: {e}")))?;
                    }
                    meta["width"] = json!(rgba.width());
                    meta["height"] = json!(rgba.height());
                }
                rm_core::assets::AssetKind::Audio => {
                    let decoded = rm_audio::decode_file(&file)
                        .map_err(|e| CliError::validation(e.to_string()))?;
                    let wav = WavData {
                        sample_rate: decoded.sample_rate,
                        channels: decoded.channels as u16,
                        bits_per_sample: 16,
                        samples: decoded.samples.clone(),
                    };
                    let (processed, report) = process_audio_import(&wav, true, Some(-1.0));
                    write(&output, &write_wav(&processed))?;
                    meta["audio"] = report;
                    // Also prove WAV round-trip parse.
                    let _ = parse_wav(&write_wav(&processed)).map_err(err)?;
                }
                _ => {
                    return Err(CliError::validation(format!(
                        "proxy not available for format {format}"
                    )))
                }
            }
            log_event(json!({
                "event": "asset.proxy",
                "output": output.display().to_string(),
                "meta": meta,
            }));
        }
        AssetCommand::Remote {
            url,
            project,
            sha256,
            name,
        } => {
            let (mut model, file) = load_project(&project)?;
            let dir = project_dir(&file);
            let bytes = fetch_remote(&url, sha256.as_deref()).map_err(err)?;
            let file_name = name.unwrap_or_else(|| {
                url.rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("remote-asset")
                    .to_string()
            });
            let staging = dir.join(".remote-staging");
            std::fs::create_dir_all(&staging).map_err(|e| CliError::io(e.to_string()))?;
            let staged = staging.join(&file_name);
            write(&staged, &bytes)?;
            let plan = plan_import(&dir, &[staged], &model.assets).map_err(err)?;
            let options = ImportOptions {
                source: url.clone(),
                ..Default::default()
            };
            let (imported, report) = execute_import(&dir, &plan, &options).map_err(err)?;
            for asset in &imported {
                model.assets.retain(|a| a.path != asset.path);
                model.assets.push(asset.clone());
            }
            if !imported.is_empty() {
                save_project(&model, &dir)?;
            }
            log_event(json!({
                "event": "asset.remote",
                "url": url,
                "bytes": bytes.len(),
                "sha256": rm_core::sha256_hex(&bytes),
                "imported": imported.iter().map(|a| a.path.clone()).collect::<Vec<_>>(),
                "report": report,
            }));
        }
        AssetCommand::Matrix => {
            log_event(json!({ "event": "asset.matrix", "matrix": interchange_matrix() }));
        }
        AssetCommand::FontSubset { file, text } => {
            let bytes = read(&file)?;
            let plan = font_subset_plan(&bytes, &text).map_err(err)?;
            log_event(json!({ "event": "asset.font_subset", "plan": plan }));
        }
    }
    Ok(())
}
