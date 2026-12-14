//! Encoder-backed preview proxy (RM-0627).
//!
//! Frame-by-frame preview is exact but slow to scrub on long
//! timelines: every seek is a render. This module renders a
//! low-resolution, optionally frame-stepped proxy of the whole
//! timeline once, encodes it to MP4 through the existing
//! `rm-encoding` ffmpeg path (draft quality), and caches it
//! under a content key. Re-opening the preview is then a cache
//! hit — a file copy, not a render — until the project, any
//! referenced asset, or the proxy parameters change, which
//! changes the key and therefore invalidates the cache entry
//! by construction (no timestamps, no mtime guessing).
//!
//! Honesty: a proxy is a preview, not a master. Resolution is
//! reduced, quality is draft, and long timelines may render
//! every Nth frame (the encode fps is divided by the same N,
//! so duration and audio sync are preserved). The report and
//! cache metadata state the proxy geometry, step, and encode
//! fps explicitly; nothing here is presented as final output.
//!
//! Plan and cache-key logic are pure and unit-tested without
//! a GPU/FFmpeg; execution reuses `render_one_frame`,
//! `cmd_mix`, and `rm_encoding::encode_mp4`.

use std::path::{Path, PathBuf};

use clap::Args;
use rm_core::Project;
use rm_render::Renderer;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{
    cmd_mix, load_assets, load_compositor, load_project, log_event, project_dir, render_one_frame,
    CliError, GovernanceArgs,
};

/// Default ceiling on rendered proxy frames. Timelines longer
/// than this render every Nth frame (see [`plan_proxy`]).
pub const DEFAULT_MAX_PROXY_FRAMES: u64 = 900;

/// Arguments for the preview-proxy verb (wired in main.rs as
/// `rustmotion preview-proxy`).
#[derive(Args, Debug, Clone)]
pub struct PreviewProxyArgs {
    /// Project directory or .ron file.
    pub project: PathBuf,
    /// Where to write the proxy MP4 (cache hits are copied
    /// here).
    #[arg(long)]
    pub output: PathBuf,
    /// Cache directory holding `<key>.mp4` + `<key>.json`
    /// entries.
    #[arg(long, default_value = ".rustmotion/preview-cache")]
    pub cache_dir: PathBuf,
    /// Proxy width ceiling (aspect preserved, never upscaled).
    #[arg(long, default_value_t = 640)]
    pub max_width: u32,
    /// Proxy height ceiling.
    #[arg(long, default_value_t = 360)]
    pub max_height: u32,
    /// Rendered-frame ceiling; longer timelines step frames.
    #[arg(long, default_value_t = DEFAULT_MAX_PROXY_FRAMES)]
    pub max_frames: u64,
    /// Skip the audio mix (silent proxy, faster).
    #[arg(long)]
    pub no_audio: bool,
    /// Ignore any cache entry and re-render.
    #[arg(long)]
    pub force: bool,
    /// Require the software (fallback) adapter — CI proof mode.
    #[arg(long)]
    pub force_fallback_adapter: bool,
    #[command(flatten)]
    pub governance: GovernanceArgs,
}

/// Project facts the proxy plan is built from.
#[derive(Debug, Clone)]
pub struct ProxySource {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_frames: u64,
}

impl ProxySource {
    pub fn from_project(project: &Project) -> ProxySource {
        ProxySource {
            name: project.name.clone(),
            width: project.width,
            height: project.height,
            fps: project.fps,
            duration_frames: project.duration_frames,
        }
    }
}

/// Proxy parameters (the cache-key inputs besides content).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProxyParams {
    pub max_width: u32,
    pub max_height: u32,
    pub max_frames: u64,
    pub include_audio: bool,
    /// Encode quality name; proxies are always draft today,
    /// recorded so a future quality knob invalidates cache.
    pub quality: String,
}

impl Default for ProxyParams {
    fn default() -> ProxyParams {
        ProxyParams {
            max_width: 640,
            max_height: 360,
            max_frames: DEFAULT_MAX_PROXY_FRAMES,
            include_audio: true,
            quality: "draft".to_string(),
        }
    }
}

/// Resolved proxy geometry/timing. Pure data from
/// [`plan_proxy`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProxyPlan {
    pub source_width: u32,
    pub source_height: u32,
    pub source_fps: u32,
    pub duration_frames: u64,
    pub proxy_width: u32,
    pub proxy_height: u32,
    /// Render every `frame_step`-th source frame (1 = all).
    pub frame_step: u64,
    /// Frames actually rendered/encoded.
    pub frame_count: u64,
    /// Encode fps: `source_fps / frame_step`, exact because
    /// the step is chosen among divisors of the source fps.
    pub encode_fps: u32,
    pub include_audio: bool,
}

impl ProxyPlan {
    /// Source frame rendered for proxy frame `index`.
    pub fn source_frame(&self, index: u64) -> u64 {
        index * self.frame_step
    }

    pub fn duration_seconds(&self) -> f64 {
        if self.source_fps == 0 {
            0.0
        } else {
            self.duration_frames as f64 / self.source_fps as f64
        }
    }
}

fn even_dimension(value: f64) -> u32 {
    let rounded = (value.round() as u32).max(2);
    if rounded.is_multiple_of(2) {
        rounded
    } else {
        rounded - 1
    }
    .max(2)
}

/// Resolve proxy geometry and frame step.
///
/// Frame step: the smallest divisor of `fps` (so encode fps
/// stays an integer and duration is preserved exactly) that
/// brings the rendered frame count at or below `max_frames`.
/// When no divisor suffices (prime fps, or an extremely long
/// timeline), the largest divisor is used and the proxy
/// renders more than `max_frames` — stated in the plan, never
/// silently time-stretched.
pub fn plan_proxy(source: &ProxySource, params: &ProxyParams) -> Result<ProxyPlan, CliError> {
    if source.width == 0 || source.height == 0 || source.fps == 0 || source.duration_frames == 0 {
        return Err(CliError::validation(
            "project has an empty timeline or zero geometry",
        ));
    }
    if params.max_width < 2 || params.max_height < 2 {
        return Err(CliError::validation(
            "proxy max width/height must be at least 2",
        ));
    }
    if params.max_frames == 0 {
        return Err(CliError::validation("proxy max frames must be at least 1"));
    }
    let scale = (params.max_width as f64 / source.width as f64)
        .min(params.max_height as f64 / source.height as f64)
        .min(1.0);
    let proxy_width = even_dimension(source.width as f64 * scale);
    let proxy_height = even_dimension(source.height as f64 * scale);

    let fps = source.fps as u64;
    let mut divisors: Vec<u64> = (1..=fps).filter(|d| fps.is_multiple_of(*d)).collect();
    divisors.sort_unstable();
    let frame_step = divisors
        .iter()
        .copied()
        .find(|step| source.duration_frames.div_ceil(*step) <= params.max_frames)
        .unwrap_or_else(|| *divisors.last().unwrap_or(&1));
    let frame_count = source.duration_frames.div_ceil(frame_step);
    Ok(ProxyPlan {
        source_width: source.width,
        source_height: source.height,
        source_fps: source.fps,
        duration_frames: source.duration_frames,
        proxy_width,
        proxy_height,
        frame_step,
        frame_count,
        encode_fps: (fps / frame_step) as u32,
        include_audio: params.include_audio,
    })
}

/// Content cache key: SHA-256 over the project file hash, the
/// sorted referenced-asset hashes, and the proxy parameters.
/// Any content or parameter change produces a different key —
/// that is the invalidation mechanism. Asset order does not
/// matter (sorted before hashing).
pub fn cache_key(
    project_sha256: &str,
    asset_hashes: &[(String, String)],
    params: &ProxyParams,
) -> String {
    let mut assets: Vec<&(String, String)> = asset_hashes.iter().collect();
    assets.sort();
    let mut hasher = Sha256::new();
    hasher.update(b"rustmotion-preview-proxy-v1\n");
    hasher.update(project_sha256.as_bytes());
    hasher.update(b"\n");
    for (path, hash) in assets {
        hasher.update(path.as_bytes());
        hasher.update(b"=");
        hasher.update(hash.as_bytes());
        hasher.update(b"\n");
    }
    hasher.update(
        format!(
            "max={}x{} frames={} audio={} quality={}",
            params.max_width,
            params.max_height,
            params.max_frames,
            params.include_audio,
            params.quality
        )
        .as_bytes(),
    );
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Cache entry metadata (`<key>.json` beside `<key>.mp4`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyCacheEntry {
    pub key: String,
    pub project_name: String,
    pub project_sha256: String,
    pub params: ProxyParams,
    pub proxy_width: u32,
    pub proxy_height: u32,
    pub frame_step: u64,
    pub frame_count: u64,
    pub encode_fps: u32,
}

pub fn cache_mp4_path(cache_dir: &Path, key: &str) -> PathBuf {
    cache_dir.join(format!("{key}.mp4"))
}

pub fn cache_metadata_path(cache_dir: &Path, key: &str) -> PathBuf {
    cache_dir.join(format!("{key}.json"))
}

/// Look up a cache entry. A hit requires both files present,
/// the MP4 non-empty, and the metadata key matching the file
/// name — a torn or foreign entry is a miss, not a hit.
pub fn cache_lookup(cache_dir: &Path, key: &str) -> Option<ProxyCacheEntry> {
    let mp4 = cache_mp4_path(cache_dir, key);
    if std::fs::metadata(&mp4).map(|m| m.len()).unwrap_or(0) == 0 {
        return None;
    }
    let text = std::fs::read_to_string(cache_metadata_path(cache_dir, key)).ok()?;
    let entry: ProxyCacheEntry = serde_json::from_str(&text).ok()?;
    if entry.key != key {
        return None;
    }
    Some(entry)
}

/// Remove one cache entry (both files). Returns true when
/// anything was removed. Normal invalidation is by key change;
/// this is for explicit eviction/corruption recovery.
pub fn cache_invalidate(cache_dir: &Path, key: &str) -> bool {
    let mp4 = std::fs::remove_file(cache_mp4_path(cache_dir, key)).is_ok();
    let meta = std::fs::remove_file(cache_metadata_path(cache_dir, key)).is_ok();
    mp4 || meta
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Hash the project file and every referenced asset. A missing
/// referenced asset is a validation error here, before any
/// rendering — the same fail-fast the validate verb gives.
pub fn content_hashes(
    project: &Project,
    project_file: &Path,
) -> Result<(String, Vec<(String, String)>), CliError> {
    let project_bytes = std::fs::read(project_file)
        .map_err(|e| CliError::io(format!("cannot read {}: {e}", project_file.display())))?;
    let dir = project_dir(project_file);
    let mut assets = Vec::new();
    for asset in project.referenced_asset_paths() {
        let path = dir.join(&asset);
        let bytes = std::fs::read(&path).map_err(|e| {
            CliError::validation(format!(
                "referenced asset {asset} cannot be read for proxy cache key: {e}"
            ))
        })?;
        assets.push((asset, sha256_hex(&bytes)));
    }
    Ok((sha256_hex(&project_bytes), assets))
}

/// Structured outcome of one preview-proxy request.
#[derive(Debug, Clone, Serialize)]
pub struct ProxyReport {
    pub cache_hit: bool,
    pub cache_key: String,
    pub output: String,
    pub cache_file: String,
    pub plan: ProxyPlan,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<Value>,
    pub validation_failures: Vec<String>,
}

/// Generate (or reuse) the preview proxy for a project.
pub fn run_preview_proxy(args: &PreviewProxyArgs) -> Result<ProxyReport, CliError> {
    let limits = args.governance.resolve()?;
    let (mut project, file) = load_project(&args.project)?;
    args.governance.apply_render_profile(&mut project)?;
    let source = ProxySource::from_project(&project);
    let params = ProxyParams {
        max_width: args.max_width,
        max_height: args.max_height,
        max_frames: args.max_frames,
        include_audio: !args.no_audio,
        quality: "draft".to_string(),
    };
    let plan = plan_proxy(&source, &params)?;
    limits
        .check_resolution(plan.proxy_width, plan.proxy_height)
        .map_err(|e| CliError::validation(e.to_string()))?;
    let (project_sha256, asset_hashes) = content_hashes(&project, &file)?;
    let key = cache_key(&project_sha256, &asset_hashes, &params);
    let cache_file = cache_mp4_path(&args.cache_dir, &key);

    if !args.force {
        if let Some(entry) = cache_lookup(&args.cache_dir, &key) {
            copy_to_output(&cache_file, &args.output)?;
            let report = ProxyReport {
                cache_hit: true,
                cache_key: key,
                output: args.output.display().to_string(),
                cache_file: cache_file.display().to_string(),
                plan,
                probe: None,
                validation_failures: Vec::new(),
            };
            log_event(json!({
                "event": "preview_proxy.cache_hit",
                "project": entry.project_name,
                "report": report,
            }));
            return Ok(report);
        }
    }

    std::fs::create_dir_all(&args.cache_dir).map_err(|e| {
        CliError::io(format!(
            "cannot create cache dir {}: {e}",
            args.cache_dir.display()
        ))
    })?;
    let frames_dir = args.cache_dir.join(format!("{key}.frames"));
    std::fs::create_dir_all(&frames_dir)
        .map_err(|e| CliError::io(format!("cannot create {}: {e}", frames_dir.display())))?;

    let result = render_and_encode(args, &project, &file, &plan, &frames_dir, &cache_file);
    let _ = std::fs::remove_dir_all(&frames_dir);
    let probe = result?;

    let failures = rm_encoding::validate_report(
        &probe,
        plan.proxy_width,
        plan.proxy_height,
        plan.encode_fps,
        plan.duration_seconds(),
        plan.include_audio,
    );
    if !failures.is_empty() {
        // Never cache an unverified proxy: the next request
        // must re-render, not hit a bad entry.
        cache_invalidate(&args.cache_dir, &key);
        return Err(CliError::verify(format!(
            "preview proxy failed ffprobe validation: {}",
            failures.join("; ")
        )));
    }

    let entry = ProxyCacheEntry {
        key: key.clone(),
        project_name: source.name.clone(),
        project_sha256,
        params,
        proxy_width: plan.proxy_width,
        proxy_height: plan.proxy_height,
        frame_step: plan.frame_step,
        frame_count: plan.frame_count,
        encode_fps: plan.encode_fps,
    };
    let metadata_text = serde_json::to_string_pretty(&entry)
        .map_err(|e| CliError::io(format!("cannot serialize cache metadata: {e}")))?;
    std::fs::write(cache_metadata_path(&args.cache_dir, &key), metadata_text)
        .map_err(|e| CliError::io(format!("cannot write cache metadata: {e}")))?;

    copy_to_output(&cache_file, &args.output)?;
    let report = ProxyReport {
        cache_hit: false,
        cache_key: key,
        output: args.output.display().to_string(),
        cache_file: cache_file.display().to_string(),
        plan,
        probe: serde_json::to_value(&probe).ok(),
        validation_failures: failures,
    };
    log_event(json!({
        "event": "preview_proxy.complete",
        "project": source.name,
        "report": report,
    }));
    Ok(report)
}

fn copy_to_output(cache_file: &Path, output: &Path) -> Result<(), CliError> {
    if cache_file == output {
        return Ok(());
    }
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| CliError::io(format!("cannot create {}: {e}", parent.display())))?;
        }
    }
    std::fs::copy(cache_file, output).map_err(|e| {
        CliError::io(format!(
            "cannot copy proxy {} to {}: {e}",
            cache_file.display(),
            output.display()
        ))
    })?;
    Ok(())
}

fn render_and_encode(
    args: &PreviewProxyArgs,
    project: &Project,
    file: &Path,
    plan: &ProxyPlan,
    frames_dir: &Path,
    cache_file: &Path,
) -> Result<rm_encoding::ProbeReport, CliError> {
    let assets = load_assets(project, file)?;
    let mut compositor = load_compositor(project, file)?;
    let renderer =
        Renderer::new(args.force_fallback_adapter).map_err(|e| CliError::render(e.to_string()))?;
    log_event(json!({
        "event": "preview_proxy.start",
        "project": project.name,
        "proxy": [plan.proxy_width, plan.proxy_height],
        "frame_step": plan.frame_step,
        "frame_count": plan.frame_count,
        "encode_fps": plan.encode_fps,
        "adapter": renderer.adapter_info(),
    }));
    for index in 0..plan.frame_count {
        let frame = plan.source_frame(index);
        render_one_frame(
            &renderer,
            project,
            file,
            &assets,
            &mut compositor,
            frame,
            plan.proxy_width,
            plan.proxy_height,
            &frames_dir.join(format!("frame_{index:06}.png")),
        )?;
    }
    let audio_wav = if plan.include_audio {
        let mix_path = frames_dir.join("mix.wav");
        cmd_mix(&args.project, &mix_path)?;
        Some(mix_path)
    } else {
        None
    };
    let limits = args.governance.resolve()?;
    rm_encoding::encode_mp4(&rm_encoding::EncodeRequest {
        frames_dir: frames_dir.to_path_buf(),
        start_frame: 0,
        frame_count: plan.frame_count,
        fps: plan.encode_fps,
        audio_wav,
        subtitles_srt: None,
        output: cache_file.to_path_buf(),
        quality: rm_encoding::Quality::Draft,
        codec: rm_encoding::Codec::H264,
        loudnorm: false,
        chapters: Vec::new(),
        threads: limits.workers,
    })
    .map_err(|e| CliError::encode(e.to_string()))
}

/// CLI entry point for `rustmotion preview-proxy` (wired in
/// main.rs).
pub fn cmd_preview_proxy(args: PreviewProxyArgs) -> Result<(), CliError> {
    run_preview_proxy(&args).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(width: u32, height: u32, fps: u32, duration_frames: u64) -> ProxySource {
        ProxySource {
            name: "test".to_string(),
            width,
            height,
            fps,
            duration_frames,
        }
    }

    #[test]
    fn plan_downscales_preserving_aspect_and_never_upscales() {
        let plan = plan_proxy(&source(1920, 1080, 30, 360), &ProxyParams::default()).expect("plan");
        assert_eq!((plan.proxy_width, plan.proxy_height), (640, 360));
        assert_eq!(plan.frame_step, 1);
        assert_eq!(plan.encode_fps, 30);
        assert_eq!(plan.frame_count, 360);

        let small =
            plan_proxy(&source(320, 240, 24, 48), &ProxyParams::default()).expect("small plan");
        assert_eq!((small.proxy_width, small.proxy_height), (320, 240));

        let portrait = plan_proxy(&source(1080, 1920, 30, 90), &ProxyParams::default())
            .expect("portrait plan");
        assert_eq!(portrait.proxy_height, 360);
        assert_eq!(portrait.proxy_width % 2, 0);
        assert!(portrait.proxy_width <= 640);
    }

    #[test]
    fn long_timeline_steps_frames_with_exact_encode_fps() {
        // 10 minutes at 30 fps = 18,000 frames; ceiling 900
        // needs step >= 20, smallest divisor of 30 that works
        // is 30 (encode fps 1, 600 frames).
        let plan = plan_proxy(&source(1920, 1080, 30, 18_000), &ProxyParams::default())
            .expect("long plan");
        assert_eq!(plan.frame_step, 30);
        assert_eq!(plan.encode_fps, 1);
        assert_eq!(plan.frame_count, 600);
        assert_eq!(plan.source_frame(599), 17_970);
        assert!((plan.duration_seconds() - 600.0).abs() < 1e-9);

        // 2 minutes at 24 fps = 2,880 frames; step 4 -> 720
        // frames at encode fps 6.
        let plan = plan_proxy(&source(1280, 720, 24, 2_880), &ProxyParams::default())
            .expect("medium plan");
        assert_eq!(plan.frame_step, 4);
        assert_eq!(plan.encode_fps, 6);
        assert_eq!(plan.frame_count, 720);

        // Prime fps: only divisors are 1 and fps itself.
        let plan = plan_proxy(&source(640, 360, 29, 2_900), &ProxyParams::default())
            .expect("prime fps plan");
        assert_eq!(plan.frame_step, 29);
        assert_eq!(plan.encode_fps, 1);
    }

    #[test]
    fn plan_rejects_invalid_inputs() {
        assert!(plan_proxy(&source(0, 360, 30, 60), &ProxyParams::default()).is_err());
        assert!(plan_proxy(&source(640, 360, 30, 0), &ProxyParams::default()).is_err());
        let params = ProxyParams {
            max_width: 1,
            ..ProxyParams::default()
        };
        assert!(plan_proxy(&source(640, 360, 30, 60), &params).is_err());
        let params = ProxyParams {
            max_frames: 0,
            ..ProxyParams::default()
        };
        assert!(plan_proxy(&source(640, 360, 30, 60), &params).is_err());
    }

    #[test]
    fn cache_key_is_content_and_parameter_addressed() {
        let params = ProxyParams::default();
        let assets = vec![
            ("assets/fox.glb".to_string(), "aa".repeat(32)),
            ("assets/music.wav".to_string(), "bb".repeat(32)),
        ];
        let key = cache_key("cc", &assets, &params);
        assert_eq!(key.len(), 64);
        // Asset order does not matter.
        let mut reversed = assets.clone();
        reversed.reverse();
        assert_eq!(key, cache_key("cc", &reversed, &params));
        // Project change invalidates.
        assert_ne!(key, cache_key("dd", &assets, &params));
        // Asset change invalidates.
        let mut changed = assets.clone();
        changed[0].1 = "ee".repeat(32);
        assert_ne!(key, cache_key("cc", &changed, &params));
        // Parameter change invalidates.
        let mut other = params.clone();
        other.max_width = 320;
        assert_ne!(key, cache_key("cc", &assets, &other));
        let mut silent = params.clone();
        silent.include_audio = false;
        assert_ne!(key, cache_key("cc", &assets, &silent));
    }

    #[test]
    fn cache_lookup_requires_both_files_and_matching_key() {
        let dir =
            std::env::temp_dir().join(format!("rm-preview-proxy-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let key = "a".repeat(64);
        assert!(cache_lookup(&dir, &key).is_none(), "empty cache misses");

        std::fs::write(cache_mp4_path(&dir, &key), b"fake-mp4").expect("write mp4");
        assert!(
            cache_lookup(&dir, &key).is_none(),
            "mp4 without metadata misses"
        );

        let entry = ProxyCacheEntry {
            key: key.clone(),
            project_name: "test".to_string(),
            project_sha256: "cc".to_string(),
            params: ProxyParams::default(),
            proxy_width: 640,
            proxy_height: 360,
            frame_step: 1,
            frame_count: 60,
            encode_fps: 30,
        };
        std::fs::write(
            cache_metadata_path(&dir, &key),
            serde_json::to_string(&entry).expect("serialize"),
        )
        .expect("write metadata");
        let hit = cache_lookup(&dir, &key).expect("complete entry hits");
        assert_eq!(hit.project_name, "test");

        // Metadata naming a different key is a miss.
        let mut foreign = entry.clone();
        foreign.key = "b".repeat(64);
        std::fs::write(
            cache_metadata_path(&dir, &key),
            serde_json::to_string(&foreign).expect("serialize"),
        )
        .expect("write foreign metadata");
        assert!(cache_lookup(&dir, &key).is_none());

        assert!(cache_invalidate(&dir, &key));
        assert!(!cache_mp4_path(&dir, &key).exists());
        assert!(
            !cache_invalidate(&dir, &key),
            "second evict removes nothing"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
