//! Phase F host binding: `rm-encoding` finishing adapter
//! (Plan 3 G15 encoding/finishing, G17 delivery).
//!
//! Phase E `bind_delivery_encoder` executes a materialized
//! chunk plan through an injected `ChunkEncoder` and left
//! "the real `rm-encoding` finishing encoder adapted to
//! `ChunkEncoder`" as integrator work. `rm-session` already
//! depends on `rm-encoding`, so this module is that adapter:
//!
//! - [`profile_for_platform`] maps a scheduled delivery's
//!   `platform` (the `pack_delivery::social_renditions`
//!   vocabulary `actuator_production` validates against) to
//!   a real `rm_encoding::finishing::DeliveryProfile`.
//!   Loudness-only platforms (`spotify`, `apple-podcasts`,
//!   `broadcast-*`) have no video profile and are refused
//!   unless the caller names an explicit profile override —
//!   inventing a rendition for them would be a silent
//!   quality decision. A platform string that is itself a
//!   profile name (`final`, `reels-9x16`, …) passes through.
//! - [`FinishingChunkEncoder`] implements `ChunkEncoder`:
//!   one planned chunk becomes one
//!   `rm_encoding::finishing::FinishRequest` (chunk frame
//!   range, delivery fps, profile codec/quality/scale/
//!   alpha/two-pass/container) and is run through an
//!   injected [`FinishRunner`]. The production runner
//!   ([`RealFinishRunner`]) calls
//!   `rm_encoding::finishing::encode_finish`, refuses a
//!   `partial` report, and receipts the real output file's
//!   byte count + SHA-256 (`sha256_file`). Tests inject a
//!   recording/failing runner, so no test here claims a
//!   codec ran — the same injected-IO law as Phase E.
//!
//! Honesty boundaries: chunk outputs are standalone
//! container files per chunk; concatenating them into one
//! delivery file (and any audio/subtitle muxing across
//! chunk boundaries — `audio_wav` is passed through whole,
//! so a caller splitting audio must slice it upstream) is
//! not done here. Publishing remains the `pack_delivery`
//! publish gate plus an approved external action.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rm_encoding::finishing::{
    delivery_profile, encode_finish, sha256_file, DeliveryProfile, FinishRequest,
};

use crate::actuator_common::{DeliveryChunk, DeliveryState};
use crate::bind_delivery_encoder::{ChunkEncoder, ChunkReceipt};

/// Map a delivery platform to a finishing profile name.
/// `None` = no honest default (loudness-only or unknown).
pub fn profile_name_for_platform(platform: &str) -> Option<&'static str> {
    match platform.trim().to_ascii_lowercase().as_str() {
        "youtube" => Some("youtube-1080p"),
        "youtube-shorts" => Some("shorts-9x16"),
        "reels" => Some("reels-9x16"),
        "tiktok" => Some("tiktok-9x16"),
        "square" => Some("square-1x1"),
        _ => None,
    }
}

/// Resolve the finishing profile for a delivery: explicit
/// override wins, then the platform mapping, then a
/// platform string that is itself a profile name.
pub fn profile_for_platform(
    platform: &str,
    profile_override: Option<&str>,
) -> Result<DeliveryProfile, String> {
    if let Some(name) = profile_override {
        return delivery_profile(name).map_err(|e| format!("encoder profile override: {e}"));
    }
    if let Some(name) = profile_name_for_platform(platform) {
        return delivery_profile(name).map_err(|e| format!("encoder profile: {e}"));
    }
    // A delivery scheduled directly against a profile name.
    if let Ok(profile) = delivery_profile(platform) {
        return Ok(profile);
    }
    Err(format!(
        "delivery platform '{platform}' has no finishing profile \
         (loudness-only or unknown); pass an explicit profile override"
    ))
}

/// What one finished chunk encode reports back. The
/// adapter cross-checks `bytes`/`digest_hex` shape before
/// receipting; `bind_delivery_encoder` re-checks the
/// receipt against the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishOutcome {
    pub bytes: u64,
    pub digest_hex: String,
    pub encoder: String,
    /// A partial encode is never receipted as a chunk.
    pub partial: bool,
}

/// Injected finishing IO: run one `FinishRequest`.
pub trait FinishRunner {
    fn run_finish(&mut self, request: &FinishRequest) -> Result<FinishOutcome, String>;
}

impl<F> FinishRunner for F
where
    F: FnMut(&FinishRequest) -> Result<FinishOutcome, String>,
{
    fn run_finish(&mut self, request: &FinishRequest) -> Result<FinishOutcome, String> {
        self(request)
    }
}

/// Production runner: real FFmpeg finishing via
/// `rm-encoding`, real output bytes + SHA-256 receipt.
/// Not exercised by unit tests (no codec claim in CI unit
/// tests); the integrator's host check / delivery run is
/// where this path earns its evidence.
#[derive(Debug, Default)]
pub struct RealFinishRunner;

impl FinishRunner for RealFinishRunner {
    fn run_finish(&mut self, request: &FinishRequest) -> Result<FinishOutcome, String> {
        let report = encode_finish(request).map_err(|e| format!("finishing encode failed: {e}"))?;
        if report.partial {
            return Err(format!(
                "finishing encode of {} is partial; refusing chunk receipt",
                request.output.display()
            ));
        }
        let bytes = std::fs::metadata(&request.output)
            .map_err(|e| format!("stat encoded chunk {}: {e}", request.output.display()))?
            .len();
        if bytes == 0 {
            return Err(format!(
                "encoded chunk {} is 0 bytes",
                request.output.display()
            ));
        }
        if report.probe.size_bytes != 0 && report.probe.size_bytes != bytes {
            return Err(format!(
                "encoded chunk {} is {bytes} bytes on disk but probe reports {}",
                request.output.display(),
                report.probe.size_bytes
            ));
        }
        let digest_hex = sha256_file(&request.output)
            .map_err(|e| format!("hash encoded chunk {}: {e}", request.output.display()))?;
        Ok(FinishOutcome {
            bytes,
            digest_hex,
            encoder: report.encoder,
            partial: false,
        })
    }
}

/// Adapter configuration: where frames live, where chunk
/// files land, and the explicit choices a delivery row
/// does not carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderAdapterConfig {
    pub frames_dir: PathBuf,
    pub output_dir: PathBuf,
    /// Wins over the platform mapping when set.
    pub profile_override: Option<String>,
    /// Passed through whole to every chunk request; see
    /// module docs on slicing audio upstream.
    pub audio_wav: Option<PathBuf>,
    pub threads: usize,
}

impl EncoderAdapterConfig {
    pub fn new(frames_dir: PathBuf, output_dir: PathBuf) -> Self {
        Self {
            frames_dir,
            output_dir,
            profile_override: None,
            audio_wav: None,
            threads: 0,
        }
    }
}

/// Output file name for one chunk. The delivery id is
/// validated as a single safe path component: a scheduled
/// id containing separators or `..` must never let the
/// encoder write outside `output_dir`.
pub fn chunk_output_name(
    delivery_id: &str,
    chunk_index: u32,
    container: &str,
) -> Result<String, String> {
    let id = delivery_id.trim();
    if id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || id.chars().any(|c| c.is_control())
    {
        return Err(format!(
            "unsafe delivery_id '{delivery_id}' for chunk output"
        ));
    }
    let container = container
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    if container.is_empty() || !container.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("unsafe container '{container}' for chunk output"));
    }
    Ok(format!("{id}-chunk{chunk_index:04}.{container}"))
}

/// Build (and validate) the `FinishRequest` for one chunk.
/// Pure: no file is touched, so tests assert the exact
/// request the real runner would receive.
pub fn build_finish_request(
    config: &EncoderAdapterConfig,
    delivery: &DeliveryState,
    chunk: &DeliveryChunk,
) -> Result<FinishRequest, String> {
    if config.frames_dir.as_os_str().is_empty() {
        return Err("encoder adapter frames_dir must not be empty".to_string());
    }
    if config.output_dir.as_os_str().is_empty() {
        return Err("encoder adapter output_dir must not be empty".to_string());
    }
    if chunk.frame_count == 0 {
        return Err(format!("chunk {} has 0 frames", chunk.index));
    }
    let fps = u32::try_from(delivery.fps)
        .map_err(|_| format!("delivery fps {} does not fit u32", delivery.fps))?;
    let profile = profile_for_platform(&delivery.platform, config.profile_override.as_deref())?;
    let output_name = chunk_output_name(&delivery.delivery_id, chunk.index, profile.container)?;
    let scale = match (profile.width, profile.height) {
        (Some(width), Some(height)) => Some((width, height)),
        _ => None,
    };
    let mut metadata = BTreeMap::new();
    metadata.insert(
        "title".to_string(),
        format!("{} chunk {}", delivery.delivery_id, chunk.index),
    );
    metadata.insert("comment".to_string(), format!("profile {}", profile.name));
    let request = FinishRequest {
        frames_dir: config.frames_dir.clone(),
        start_frame: chunk.start_frame,
        frame_count: chunk.frame_count,
        fps,
        audio_wav: config.audio_wav.clone(),
        output: config.output_dir.join(&output_name),
        codec: profile.codec,
        quality: profile.quality,
        alpha: profile.alpha,
        two_pass: profile.two_pass,
        scale,
        metadata,
        threads: config.threads,
        ..FinishRequest::default()
    };
    request
        .validate()
        .map_err(|e| format!("finishing request for chunk {} invalid: {e}", chunk.index))?;
    Ok(request)
}

/// `ChunkEncoder` over the real finishing pipeline (or an
/// injected runner in tests).
pub struct FinishingChunkEncoder<R>
where
    R: FinishRunner,
{
    config: EncoderAdapterConfig,
    runner: R,
    /// Encoder name from the most recent chunk, for logs.
    last_encoder: Option<String>,
}

impl<R> FinishingChunkEncoder<R>
where
    R: FinishRunner,
{
    pub fn new(config: EncoderAdapterConfig, runner: R) -> Self {
        Self {
            config,
            runner,
            last_encoder: None,
        }
    }

    pub fn config(&self) -> &EncoderAdapterConfig {
        &self.config
    }

    pub fn runner(&self) -> &R {
        &self.runner
    }

    pub fn last_encoder(&self) -> Option<&str> {
        self.last_encoder.as_deref()
    }
}

impl FinishingChunkEncoder<RealFinishRunner> {
    /// Production adapter: real `encode_finish` runner.
    pub fn real(config: EncoderAdapterConfig) -> Self {
        Self::new(config, RealFinishRunner)
    }
}

impl<R> ChunkEncoder for FinishingChunkEncoder<R>
where
    R: FinishRunner,
{
    fn encode_chunk(
        &mut self,
        delivery: &DeliveryState,
        chunk: &DeliveryChunk,
    ) -> Result<ChunkReceipt, String> {
        let request = build_finish_request(&self.config, delivery, chunk)?;
        let outcome = self.runner.run_finish(&request)?;
        if outcome.partial {
            return Err(format!(
                "finishing encode of chunk {} is partial; refusing receipt",
                chunk.index
            ));
        }
        if outcome.bytes == 0 {
            return Err(format!(
                "finishing encode of chunk {} produced 0 bytes",
                chunk.index
            ));
        }
        let digest = &outcome.digest_hex;
        if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!(
                "finishing encode of chunk {} returned a malformed sha256 digest",
                chunk.index
            ));
        }
        self.last_encoder = Some(outcome.encoder);
        let output_name = request
            .output
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(ChunkReceipt {
            index: chunk.index,
            start_frame: chunk.start_frame,
            frame_count: chunk.frame_count,
            bytes: outcome.bytes,
            digest_hex: outcome.digest_hex,
            output_name,
        })
    }
}

/// Convenience for the integrator: is `path` inside
/// `output_dir` after joining a chunk name? (Lexical; the
/// name validation above is the real guard.)
pub fn output_path(config: &EncoderAdapterConfig, output_name: &str) -> PathBuf {
    config.output_dir.join(Path::new(output_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind_delivery_encoder::{execute_delivery, ResumeSet};

    fn delivery(platform: &str) -> DeliveryState {
        DeliveryState {
            delivery_id: "delivery-abc".to_string(),
            platform: platform.to_string(),
            total_frames: 90,
            fps: 30,
            chunk_frames: 45,
            chunks: vec![
                DeliveryChunk {
                    index: 0,
                    start_frame: 0,
                    frame_count: 45,
                },
                DeliveryChunk {
                    index: 1,
                    start_frame: 45,
                    frame_count: 45,
                },
            ],
            status: "scheduled".to_string(),
        }
    }

    fn config() -> EncoderAdapterConfig {
        EncoderAdapterConfig::new(PathBuf::from("frames"), PathBuf::from("out"))
    }

    #[test]
    fn platform_mapping_and_loudness_only_refusal() {
        assert_eq!(
            profile_for_platform("youtube", None).unwrap().name,
            "youtube-1080p"
        );
        assert_eq!(
            profile_for_platform("reels", None).unwrap().name,
            "reels-9x16"
        );
        assert_eq!(profile_for_platform("final", None).unwrap().name, "final");
        // Loudness-only platform: no invented rendition.
        assert!(profile_for_platform("spotify", None).is_err());
        assert_eq!(
            profile_for_platform("spotify", Some("podcast-video"))
                .unwrap()
                .name,
            "podcast-video"
        );
        assert!(profile_for_platform("nope", None).is_err());
        assert!(profile_for_platform("youtube", Some("nope")).is_err());
    }

    #[test]
    fn finish_request_carries_chunk_range_profile_and_output() {
        let delivery = delivery("reels");
        let request = build_finish_request(&config(), &delivery, &delivery.chunks[1]).unwrap();
        assert_eq!(request.start_frame, 45);
        assert_eq!(request.frame_count, 45);
        assert_eq!(request.fps, 30);
        assert_eq!(request.scale, Some((1080, 1920)));
        assert_eq!(
            request.output,
            PathBuf::from("out/delivery-abc-chunk0001.mp4")
        );
        assert_eq!(request.container(), "mp4");
    }

    #[test]
    fn unsafe_delivery_id_never_reaches_output_path() {
        let mut delivery = delivery("youtube");
        delivery.delivery_id = "../escape".to_string();
        assert!(build_finish_request(&config(), &delivery, &delivery.chunks[0]).is_err());
        assert!(chunk_output_name("a/b", 0, "mp4").is_err());
        assert!(chunk_output_name("ok", 3, "../mp4").is_err());
        assert_eq!(
            chunk_output_name("ok", 3, ".mp4").unwrap(),
            "ok-chunk0003.mp4"
        );
    }

    #[test]
    fn adapter_drives_execute_delivery_end_to_end() {
        let mut delivery = delivery("youtube");
        let seen: std::rc::Rc<std::cell::RefCell<Vec<(u64, u64)>>> = Default::default();
        let seen_clone = seen.clone();
        let runner = move |request: &FinishRequest| {
            seen_clone
                .borrow_mut()
                .push((request.start_frame, request.frame_count));
            Ok(FinishOutcome {
                bytes: 1_000 + request.frame_count,
                digest_hex: "a".repeat(64),
                encoder: "libx264".to_string(),
                partial: false,
            })
        };
        let mut encoder = FinishingChunkEncoder::new(config(), runner);
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encoded");
        assert_eq!(delivery.status, "encoded");
        assert_eq!(receipt.chunks.len(), 2);
        assert_eq!(receipt.chunks[1].output_name, "delivery-abc-chunk0001.mp4");
        assert_eq!(*seen.borrow(), vec![(0, 45), (45, 45)]);
        assert_eq!(encoder.last_encoder(), Some("libx264"));
    }

    #[test]
    fn partial_zero_and_bad_digest_outcomes_are_refused() {
        let delivery = delivery("youtube");
        for outcome in [
            FinishOutcome {
                bytes: 10,
                digest_hex: "a".repeat(64),
                encoder: "libx264".to_string(),
                partial: true,
            },
            FinishOutcome {
                bytes: 0,
                digest_hex: "a".repeat(64),
                encoder: "libx264".to_string(),
                partial: false,
            },
            FinishOutcome {
                bytes: 10,
                digest_hex: "xyz".to_string(),
                encoder: "libx264".to_string(),
                partial: false,
            },
        ] {
            let mut encoder =
                FinishingChunkEncoder::new(config(), move |_: &FinishRequest| Ok(outcome.clone()));
            assert!(encoder
                .encode_chunk(&delivery, &delivery.chunks[0])
                .is_err());
        }
    }

    #[test]
    fn runner_failure_stops_plan_with_resume_receipts() {
        let mut delivery = delivery("tiktok");
        let mut calls = 0usize;
        let runner = move |_request: &FinishRequest| {
            calls += 1;
            if calls == 2 {
                return Err("ffmpeg exited 1 (injected)".to_string());
            }
            Ok(FinishOutcome {
                bytes: 500,
                digest_hex: "b".repeat(64),
                encoder: "libx264".to_string(),
                partial: false,
            })
        };
        let mut encoder = FinishingChunkEncoder::new(config(), runner);
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encode_failed");
        assert_eq!(receipt.chunks.len(), 1);
        assert_eq!(delivery.status, "encode_failed");
    }
}
