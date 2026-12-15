//! Distributed rendering: split a project's frame range into
//! chunks that independent jobs render in parallel, then verify
//! and assemble the results.
//!
//! The contract is manifest-driven and paranoid, because chunks
//! come back from machines you do not control:
//!
//! - A [`RenderPlan`] pins the project file's SHA-256, the exact
//!   frame range, resolution, fps, and the chunk tiling. Its
//!   `plan_hash` is a SHA-256 over the plan's canonical JSON, so
//!   any edit to the plan is detectable.
//! - Each rendered chunk carries a [`ChunkManifest`] naming the
//!   plan hash, the project hash, the adapter that rendered it,
//!   and every frame file with its size and SHA-256.
//! - [`verify_chunks`] refuses assembly unless every chunk is
//!   present exactly once, ranges tile the plan range with no
//!   gaps or overlaps, hashes match the plan (mixed-version
//!   frames are rejected), and every frame file exists with the
//!   recorded size, hash, and PNG dimensions.
//!
//! Encoding itself lives in `rm-encoding`; this crate verifies
//! and collects frames, the CLI mixes audio/subtitles and encodes.
#![forbid(unsafe_code)]

pub mod queue;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pipeline_artifacts;
pub mod pipeline_jobs;
pub mod pipeline_queue;
pub mod pipeline_schedule;
pub mod pipeline_workers;

// Phase C wiring: execution models (docs/mega/c-exec-cells.md).
pub mod exec_journal;
pub mod exec_transport;
pub mod exec_worker;

// Phase D wiring: execution hosts (docs/mega/d-hosts-cells.md).
pub mod bind_coordinator;
pub mod bind_job_source;

// Phase F wiring: journal rebuild + worker CLI logic
// (docs/mega/f-gh-cells.md).
pub mod bind2_journal_rebuild;
pub mod bind2_worker_cli;

// Phase G wiring: coordinator restore + worker executors/drain
// (docs/mega/g-gh-cells.md).
pub mod bind3_coordinator_restore;
pub mod bind3_worker_drain;
pub mod bind3_worker_executors;
pub mod host_journal;
pub mod host_transport;
pub mod host_worker;

// Domain G fix phase (docs/mega/fix-g-audit.md): write-only
// remaining-cell engines (mega/w-g) + live adoption
// (mega/h-gh bind4), wired in the documented order.
pub mod bind4_coordinator_storage;
pub mod bind4_drain_poll;
pub mod bind4_render_chunk_handler;
pub mod write_g_catalog;
pub mod write_g_harden;
pub mod write_g_proof;
pub mod write_g_surfaces;
pub mod write_g_ws16;
pub mod write_g_ws17;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Hard cap on parallel chunks. GitHub Actions matrices allow far
/// more, but every chunk is a full job (checkout + build); beyond
/// 64 the overhead dwarfs the rendering. The cap is also a
/// deliberate acceptable-use guardrail: this system is for
/// proof/preview renders of the project's own examples, not a
/// production render farm.
pub const MAX_CHUNKS: usize = 64;

/// Current plan/manifest format version.
pub const DISTRIBUTED_FORMAT_VERSION: u32 = 1;

/// File name each chunk directory carries.
pub const CHUNK_MANIFEST_NAME: &str = "chunk-manifest.json";

#[derive(Debug, thiserror::Error)]
pub enum DistributedError {
    #[error("invalid chunk plan: {0}")]
    Plan(String),
    #[error("chunk {index} is missing (frames {frame_start}-{frame_end} were never rendered)")]
    MissingChunk {
        index: usize,
        frame_start: u64,
        frame_end: u64,
    },
    #[error("chunk {index} was supplied more than once ({first} and {second})")]
    DuplicateChunk {
        index: usize,
        first: String,
        second: String,
    },
    #[error("chunk manifest in {dir} does not belong to this plan: {detail}")]
    MismatchedChunk { dir: String, detail: String },
    #[error("frame {frame} of chunk {chunk} is missing: {path} does not exist")]
    MissingFrame {
        chunk: usize,
        frame: u64,
        path: String,
    },
    #[error("frame {frame} of chunk {chunk} failed integrity check: {detail}")]
    FrameIntegrity {
        chunk: usize,
        frame: u64,
        detail: String,
    },
    #[error("cannot read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {detail}")]
    Parse { path: String, detail: String },
}

fn io(path: &Path, source: std::io::Error) -> DistributedError {
    DistributedError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// SHA-256 of `bytes` as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One chunk of a render plan: an inclusive frame range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkSpec {
    pub index: usize,
    pub frame_start: u64,
    pub frame_end: u64,
}

impl ChunkSpec {
    pub fn frame_count(&self) -> u64 {
        self.frame_end - self.frame_start + 1
    }
    /// `START-END` as the CLI `--frames` argument spells it.
    pub fn range_label(&self) -> String {
        format!("{}-{}", self.frame_start, self.frame_end)
    }
}

/// Split `total_frames` starting at `frame_start` into chunks of
/// at most `chunk_size` frames. The last chunk takes the
/// remainder. Errors name the minimum legal chunk size when the
/// [`MAX_CHUNKS`] cap would be exceeded.
pub fn plan_chunks(
    frame_start: u64,
    total_frames: u64,
    chunk_size: u64,
) -> Result<Vec<ChunkSpec>, DistributedError> {
    if total_frames == 0 {
        return Err(DistributedError::Plan(
            "total frame count must be at least 1".into(),
        ));
    }
    if chunk_size == 0 {
        return Err(DistributedError::Plan(
            "chunk size must be at least 1 frame".into(),
        ));
    }
    let count = total_frames.div_ceil(chunk_size);
    if count > MAX_CHUNKS as u64 {
        let min_size = total_frames.div_ceil(MAX_CHUNKS as u64);
        return Err(DistributedError::Plan(format!(
            "{total_frames} frames at chunk size {chunk_size} needs {count} chunks, \
             over the {MAX_CHUNKS}-chunk cap; use --chunk-size {min_size} or larger"
        )));
    }
    let mut chunks = Vec::with_capacity(count as usize);
    let mut start = frame_start;
    let mut remaining = total_frames;
    while remaining > 0 {
        let take = chunk_size.min(remaining);
        chunks.push(ChunkSpec {
            index: chunks.len(),
            frame_start: start,
            frame_end: start + take - 1,
        });
        start += take;
        remaining -= take;
    }
    Ok(chunks)
}

/// Split `total_frames` into exactly `chunk_count` balanced chunks
/// (sizes differ by at most one frame; earlier chunks take the
/// remainder). `chunk_count` is capped at [`MAX_CHUNKS`] and at
/// the frame count.
pub fn plan_chunks_by_count(
    frame_start: u64,
    total_frames: u64,
    chunk_count: usize,
) -> Result<Vec<ChunkSpec>, DistributedError> {
    if total_frames == 0 {
        return Err(DistributedError::Plan(
            "total frame count must be at least 1".into(),
        ));
    }
    if chunk_count == 0 || chunk_count > MAX_CHUNKS {
        return Err(DistributedError::Plan(format!(
            "chunk count must be between 1 and {MAX_CHUNKS}, got {chunk_count}"
        )));
    }
    if chunk_count as u64 > total_frames {
        return Err(DistributedError::Plan(format!(
            "chunk count {chunk_count} exceeds the {total_frames} frames available"
        )));
    }
    let base = total_frames / chunk_count as u64;
    let extra = total_frames % chunk_count as u64;
    let mut chunks = Vec::with_capacity(chunk_count);
    let mut start = frame_start;
    for index in 0..chunk_count {
        let take = base + u64::from((index as u64) < extra);
        chunks.push(ChunkSpec {
            index,
            frame_start: start,
            frame_end: start + take - 1,
        });
        start += take;
    }
    Ok(chunks)
}

/// An immutable render plan: everything a chunk job needs to
/// render its slice, and everything assembly needs to prove the
/// slices belong together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderPlan {
    pub format_version: u32,
    /// Project path as given to `rustmotion plan` (relative paths
    /// stay relative so the plan is portable across checkouts).
    pub project_path: String,
    pub project_name: String,
    /// SHA-256 of the project.ron bytes at plan time.
    pub project_sha256: String,
    pub frame_start: u64,
    pub frame_end: u64,
    pub total_frames: u64,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    /// draft | standard | high (rm-encoding quality preset).
    pub quality: String,
    pub chunks: Vec<ChunkSpec>,
    /// Git commit the plan was created from, when known
    /// (GITHUB_SHA in CI). Informational; hashes are the proof.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_sha: Option<String>,
    /// SHA-256 over this plan's canonical JSON with this field
    /// blanked. Set by [`RenderPlan::seal`].
    pub plan_hash: String,
}

impl RenderPlan {
    /// Fill in `plan_hash`. Call once after constructing the plan.
    pub fn seal(&mut self) {
        self.plan_hash = self.compute_hash();
    }

    fn compute_hash(&self) -> String {
        let mut blanked = self.clone();
        blanked.plan_hash = String::new();
        // Struct field order is fixed, so serde_json output is a
        // canonical form for hashing purposes.
        let json = serde_json::to_string(&blanked).unwrap_or_default();
        sha256_hex(json.as_bytes())
    }

    /// True when `plan_hash` matches the plan's contents (i.e. the
    /// plan file was not edited after sealing).
    pub fn hash_is_valid(&self) -> bool {
        !self.plan_hash.is_empty() && self.plan_hash == self.compute_hash()
    }

    pub fn chunk(&self, index: usize) -> Option<&ChunkSpec> {
        self.chunks.iter().find(|c| c.index == index)
    }

    /// GitHub Actions matrix JSON:
    /// `{"include":[{"chunk":0,"frame_start":0,"frame_end":59,"frames":"0-59"}, ...]}`
    pub fn github_matrix(&self) -> serde_json::Value {
        serde_json::json!({
            "include": self.chunks.iter().map(|c| serde_json::json!({
                "chunk": c.index,
                "frame_start": c.frame_start,
                "frame_end": c.frame_end,
                "frames": c.range_label(),
            })).collect::<Vec<_>>(),
        })
    }

    /// Structural self-check: version, hash, and that the chunk
    /// tiling covers [frame_start, frame_end] exactly once.
    pub fn validate(&self) -> Result<(), DistributedError> {
        if self.format_version != DISTRIBUTED_FORMAT_VERSION {
            return Err(DistributedError::Plan(format!(
                "unsupported plan format version {} (expected {})",
                self.format_version, DISTRIBUTED_FORMAT_VERSION
            )));
        }
        if !self.hash_is_valid() {
            return Err(DistributedError::Plan(
                "plan_hash does not match the plan contents — the plan file was \
                 edited after creation; re-run `rustmotion plan`"
                    .into(),
            ));
        }
        if self.total_frames != self.frame_end - self.frame_start + 1 {
            return Err(DistributedError::Plan(format!(
                "total_frames {} does not match range {}-{}",
                self.total_frames, self.frame_start, self.frame_end
            )));
        }
        if self.chunks.is_empty() || self.chunks.len() > MAX_CHUNKS {
            return Err(DistributedError::Plan(format!(
                "plan has {} chunks, outside 1..={MAX_CHUNKS}",
                self.chunks.len()
            )));
        }
        let mut expected_start = self.frame_start;
        for (position, chunk) in self.chunks.iter().enumerate() {
            if chunk.index != position {
                return Err(DistributedError::Plan(format!(
                    "chunk at position {position} has index {}",
                    chunk.index
                )));
            }
            if chunk.frame_start != expected_start || chunk.frame_end < chunk.frame_start {
                return Err(DistributedError::Plan(format!(
                    "chunk {} covers {}-{}, expected it to start at {expected_start} \
                     (gap or overlap in the tiling)",
                    chunk.index, chunk.frame_start, chunk.frame_end
                )));
            }
            expected_start = chunk.frame_end + 1;
        }
        if expected_start != self.frame_end + 1 {
            return Err(DistributedError::Plan(format!(
                "chunks end at frame {}, plan range ends at {}",
                expected_start - 1,
                self.frame_end
            )));
        }
        Ok(())
    }

    pub fn save(&self, path: &Path) -> Result<(), DistributedError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| DistributedError::Parse {
            path: path.display().to_string(),
            detail: e.to_string(),
        })?;
        std::fs::write(path, json).map_err(|e| io(path, e))
    }

    pub fn load(path: &Path) -> Result<RenderPlan, DistributedError> {
        let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
        let plan: RenderPlan =
            serde_json::from_str(&text).map_err(|e| DistributedError::Parse {
                path: path.display().to_string(),
                detail: e.to_string(),
            })?;
        plan.validate()?;
        Ok(plan)
    }
}

/// The adapter that rendered a chunk, recorded for honesty: a
/// software-rendered chunk must never masquerade as GPU output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterRecord {
    pub name: String,
    pub backend: String,
    pub device_type: String,
}

/// One rendered frame file, pinned by size and hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameRecord {
    pub frame: u64,
    pub file: String,
    pub size_bytes: u64,
    pub sha256: String,
}

/// What a chunk job writes next to its frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChunkManifest {
    pub format_version: u32,
    pub plan_hash: String,
    pub project_sha256: String,
    pub chunk_index: usize,
    pub frame_start: u64,
    pub frame_end: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub adapter: AdapterRecord,
    pub frames: Vec<FrameRecord>,
}

impl ChunkManifest {
    pub fn load(path: &Path) -> Result<ChunkManifest, DistributedError> {
        let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
        serde_json::from_str(&text).map_err(|e| DistributedError::Parse {
            path: path.display().to_string(),
            detail: e.to_string(),
        })
    }

    pub fn save(&self, path: &Path) -> Result<(), DistributedError> {
        let json = serde_json::to_string_pretty(self).map_err(|e| DistributedError::Parse {
            path: path.display().to_string(),
            detail: e.to_string(),
        })?;
        std::fs::write(path, json).map_err(|e| io(path, e))
    }
}

/// Canonical frame file name (matches the CLI render naming).
pub fn frame_file_name(frame: u64) -> String {
    format!("frame_{frame:06}.png")
}

/// Find chunk manifests under `dir`: `dir/chunk-manifest.json`
/// itself, plus one level of subdirectories (the layout
/// actions/download-artifact produces with one directory per
/// chunk artifact). Returns (chunk directory, manifest) pairs.
pub fn discover_chunks(dir: &Path) -> Result<Vec<(PathBuf, ChunkManifest)>, DistributedError> {
    let mut found = Vec::new();
    let direct = dir.join(CHUNK_MANIFEST_NAME);
    if direct.is_file() {
        found.push((dir.to_path_buf(), ChunkManifest::load(&direct)?));
    }
    let entries = std::fs::read_dir(dir).map_err(|e| io(dir, e))?;
    let mut subdirs: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    subdirs.sort();
    for subdir in subdirs {
        let manifest_path = subdir.join(CHUNK_MANIFEST_NAME);
        if manifest_path.is_file() {
            found.push((subdir, ChunkManifest::load(&manifest_path)?));
        }
    }
    Ok(found)
}

/// A verified set of chunks, ordered by chunk index, ready to
/// collect. Constructed only by [`verify_chunks`].
#[derive(Debug)]
pub struct VerifiedChunks {
    /// (chunk directory, manifest) in chunk-index order.
    pub chunks: Vec<(PathBuf, ChunkManifest)>,
    pub total_frames: u64,
}

/// Verify supplied chunks against the plan. Every failure names
/// the exact chunk/frame at fault. Checks, in order: plan
/// self-consistency, duplicate chunk indices, manifest-to-plan
/// identity (plan hash, project hash, range, dimensions, fps),
/// missing chunks, then per-frame existence/size/hash/PNG
/// dimensions.
pub fn verify_chunks(
    plan: &RenderPlan,
    supplied: Vec<(PathBuf, ChunkManifest)>,
) -> Result<VerifiedChunks, DistributedError> {
    plan.validate()?;

    let mut by_index: BTreeMap<usize, (PathBuf, ChunkManifest)> = BTreeMap::new();
    for (dir, manifest) in supplied {
        if let Some((first_dir, _)) = by_index.get(&manifest.chunk_index) {
            return Err(DistributedError::DuplicateChunk {
                index: manifest.chunk_index,
                first: first_dir.display().to_string(),
                second: dir.display().to_string(),
            });
        }
        by_index.insert(manifest.chunk_index, (dir, manifest));
    }

    for (dir, manifest) in by_index.values() {
        let mismatch = |detail: String| DistributedError::MismatchedChunk {
            dir: dir.display().to_string(),
            detail,
        };
        if manifest.format_version != DISTRIBUTED_FORMAT_VERSION {
            return Err(mismatch(format!(
                "unsupported chunk manifest format version {}",
                manifest.format_version
            )));
        }
        if manifest.plan_hash != plan.plan_hash {
            return Err(mismatch(format!(
                "plan_hash {} does not match this plan's {} — frames from a \
                 different plan/version must not be mixed",
                manifest.plan_hash, plan.plan_hash
            )));
        }
        if manifest.project_sha256 != plan.project_sha256 {
            return Err(mismatch(format!(
                "project_sha256 {} does not match the plan's {} — the project \
                 changed after planning",
                manifest.project_sha256, plan.project_sha256
            )));
        }
        let Some(spec) = plan.chunk(manifest.chunk_index) else {
            return Err(mismatch(format!(
                "chunk index {} is not in the plan ({} chunks)",
                manifest.chunk_index,
                plan.chunks.len()
            )));
        };
        if manifest.frame_start != spec.frame_start || manifest.frame_end != spec.frame_end {
            return Err(mismatch(format!(
                "chunk {} manifest covers frames {}-{}, plan says {}-{}",
                manifest.chunk_index,
                manifest.frame_start,
                manifest.frame_end,
                spec.frame_start,
                spec.frame_end
            )));
        }
        if manifest.width != plan.width
            || manifest.height != plan.height
            || manifest.fps != plan.fps
        {
            return Err(mismatch(format!(
                "chunk {} is {}x{}@{}fps, plan is {}x{}@{}fps",
                manifest.chunk_index,
                manifest.width,
                manifest.height,
                manifest.fps,
                plan.width,
                plan.height,
                plan.fps
            )));
        }
        if manifest.frames.len() as u64 != spec.frame_count() {
            return Err(mismatch(format!(
                "chunk {} manifest lists {} frames, its range {}-{} needs {}",
                manifest.chunk_index,
                manifest.frames.len(),
                spec.frame_start,
                spec.frame_end,
                spec.frame_count()
            )));
        }
    }

    for spec in &plan.chunks {
        if !by_index.contains_key(&spec.index) {
            return Err(DistributedError::MissingChunk {
                index: spec.index,
                frame_start: spec.frame_start,
                frame_end: spec.frame_end,
            });
        }
    }

    // Per-frame integrity: exact sequence, existence, size, hash,
    // PNG dimensions.
    for (dir, manifest) in by_index.values() {
        for (offset, record) in manifest.frames.iter().enumerate() {
            let expected_frame = manifest.frame_start + offset as u64;
            let integrity = |detail: String| DistributedError::FrameIntegrity {
                chunk: manifest.chunk_index,
                frame: record.frame,
                detail,
            };
            if record.frame != expected_frame {
                return Err(integrity(format!(
                    "manifest frame sequence breaks at position {offset}: \
                     expected frame {expected_frame}, found {}",
                    record.frame
                )));
            }
            if record.file != frame_file_name(record.frame) {
                return Err(integrity(format!(
                    "frame {} is named '{}', expected '{}'",
                    record.frame,
                    record.file,
                    frame_file_name(record.frame)
                )));
            }
            let path = dir.join(&record.file);
            let bytes = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(DistributedError::MissingFrame {
                        chunk: manifest.chunk_index,
                        frame: record.frame,
                        path: path.display().to_string(),
                    });
                }
                Err(e) => return Err(io(&path, e)),
            };
            if bytes.len() as u64 != record.size_bytes {
                return Err(integrity(format!(
                    "{} is {} bytes, manifest recorded {}",
                    path.display(),
                    bytes.len(),
                    record.size_bytes
                )));
            }
            let hash = sha256_hex(&bytes);
            if hash != record.sha256 {
                return Err(integrity(format!(
                    "{} sha256 {hash} does not match manifest {}",
                    path.display(),
                    record.sha256
                )));
            }
            let (w, h) = image::image_dimensions(&path).map_err(|e| {
                integrity(format!("{} is not a readable image: {e}", path.display()))
            })?;
            if w != plan.width || h != plan.height {
                return Err(integrity(format!(
                    "{} is {w}x{h}, plan requires {}x{}",
                    path.display(),
                    plan.width,
                    plan.height
                )));
            }
        }
    }

    Ok(VerifiedChunks {
        chunks: by_index.into_values().collect(),
        total_frames: plan.total_frames,
    })
}

/// Copy verified frames into `dest` in frame order, keeping the
/// canonical `frame_XXXXXX.png` names the encoder expects.
/// Returns the number of frames collected.
pub fn collect_frames(verified: &VerifiedChunks, dest: &Path) -> Result<u64, DistributedError> {
    std::fs::create_dir_all(dest).map_err(|e| io(dest, e))?;
    let mut collected = 0u64;
    for (dir, manifest) in &verified.chunks {
        for record in &manifest.frames {
            let from = dir.join(&record.file);
            let to = dest.join(&record.file);
            std::fs::copy(&from, &to).map_err(|e| io(&from, e))?;
            collected += 1;
        }
    }
    Ok(collected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(total: u64, chunk_size: u64) -> RenderPlan {
        let mut plan = RenderPlan {
            format_version: DISTRIBUTED_FORMAT_VERSION,
            project_path: "projects/examples/fox-dialogue".into(),
            project_name: "fox-dialogue".into(),
            project_sha256: "a".repeat(64),
            frame_start: 0,
            frame_end: total - 1,
            total_frames: total,
            fps: 30,
            width: 640,
            height: 360,
            quality: "standard".into(),
            chunks: plan_chunks(0, total, chunk_size).unwrap(),
            git_sha: None,
            plan_hash: String::new(),
        };
        plan.seal();
        plan
    }

    #[test]
    fn chunk_planning_edges() {
        // Single frame.
        let chunks = plan_chunks(0, 1, 60).unwrap();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].range_label(), "0-0");
        // Exact division: the gate configuration, 360 / 60 = 6.
        let chunks = plan_chunks(0, 360, 60).unwrap();
        assert_eq!(chunks.len(), 6);
        assert_eq!(chunks[5].range_label(), "300-359");
        // Remainder lands in the last chunk.
        let chunks = plan_chunks(10, 100, 30).unwrap();
        let labels: Vec<String> = chunks.iter().map(|c| c.range_label()).collect();
        assert_eq!(labels, ["10-39", "40-69", "70-99", "100-109"]);
        // Chunk size larger than the range: one chunk.
        assert_eq!(plan_chunks(0, 12, 600).unwrap().len(), 1);
        // Zeroes rejected.
        assert!(plan_chunks(0, 0, 60).is_err());
        assert!(plan_chunks(0, 60, 0).is_err());
        // Cap: error names the minimum legal chunk size.
        let err = plan_chunks(0, 6400, 60).unwrap_err().to_string();
        assert!(err.contains("64-chunk cap"), "{err}");
        assert!(err.contains("--chunk-size 100"), "{err}");
        // Exactly at the cap is fine.
        assert_eq!(plan_chunks(0, 3840, 60).unwrap().len(), 64);
    }

    #[test]
    fn chunk_planning_by_count_is_balanced() {
        let chunks = plan_chunks_by_count(0, 360, 6).unwrap();
        assert!(chunks.iter().all(|c| c.frame_count() == 60));
        let chunks = plan_chunks_by_count(0, 10, 3).unwrap();
        let sizes: Vec<u64> = chunks.iter().map(|c| c.frame_count()).collect();
        assert_eq!(sizes, [4, 3, 3]);
        assert_eq!(chunks[2].frame_end, 9);
        assert!(plan_chunks_by_count(0, 10, 0).is_err());
        assert!(plan_chunks_by_count(0, 10, 65).is_err());
        assert!(plan_chunks_by_count(0, 10, 11).is_err());
    }

    #[test]
    fn plan_hash_seals_and_detects_edits() {
        let mut p = plan(360, 60);
        assert!(p.hash_is_valid());
        p.validate().unwrap();
        // Serde roundtrip preserves validity.
        let json = serde_json::to_string(&p).unwrap();
        let back: RenderPlan = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
        back.validate().unwrap();
        // Any edit breaks the seal.
        p.width = 1280;
        assert!(!p.hash_is_valid());
        assert!(p.validate().is_err());
    }

    #[test]
    fn github_matrix_shape() {
        let matrix = plan(360, 60).github_matrix();
        let include = matrix["include"].as_array().unwrap();
        assert_eq!(include.len(), 6);
        assert_eq!(include[0]["chunk"], 0);
        assert_eq!(include[0]["frames"], "0-59");
        assert_eq!(include[5]["frame_start"], 300);
        assert_eq!(include[5]["frame_end"], 359);
    }

    /// Write a real 4x2 PNG frame set for a tiny plan in a temp
    /// dir, returning (plan, supplied chunks). Frames are written
    /// with the image crate so dimension checks see real PNGs.
    fn fixture() -> (RenderPlan, Vec<(PathBuf, ChunkManifest)>, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "rm-distributed-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut p = plan(6, 3); // chunks 0-2, 3-5
        p.width = 4;
        p.height = 2;
        p.seal();
        let mut supplied = Vec::new();
        for spec in &p.chunks {
            let dir = root.join(format!("chunk-{}", spec.index));
            std::fs::create_dir_all(&dir).unwrap();
            let mut records = Vec::new();
            for frame in spec.frame_start..=spec.frame_end {
                let img = image::RgbaImage::from_pixel(
                    4,
                    2,
                    image::Rgba([(frame * 40) as u8, 90, 160, 255]),
                );
                let name = frame_file_name(frame);
                let path = dir.join(&name);
                img.save(&path).unwrap();
                let bytes = std::fs::read(&path).unwrap();
                records.push(FrameRecord {
                    frame,
                    file: name,
                    size_bytes: bytes.len() as u64,
                    sha256: sha256_hex(&bytes),
                });
            }
            let manifest = ChunkManifest {
                format_version: DISTRIBUTED_FORMAT_VERSION,
                plan_hash: p.plan_hash.clone(),
                project_sha256: p.project_sha256.clone(),
                chunk_index: spec.index,
                frame_start: spec.frame_start,
                frame_end: spec.frame_end,
                width: 4,
                height: 2,
                fps: 30,
                adapter: AdapterRecord {
                    name: "llvmpipe".into(),
                    backend: "Vulkan".into(),
                    device_type: "Cpu".into(),
                },
                frames: records,
            };
            manifest.save(&dir.join(CHUNK_MANIFEST_NAME)).unwrap();
            supplied.push((dir, manifest));
        }
        (p, supplied, root)
    }

    #[test]
    fn verify_and_collect_happy_path() {
        let (p, supplied, root) = fixture();
        // Discovery finds both chunk dirs.
        let discovered = discover_chunks(&root).unwrap();
        assert_eq!(discovered.len(), 2);
        let verified = verify_chunks(&p, supplied).unwrap();
        assert_eq!(verified.total_frames, 6);
        let dest = root.join("collected");
        assert_eq!(collect_frames(&verified, &dest).unwrap(), 6);
        for frame in 0..6 {
            assert!(dest.join(frame_file_name(frame)).is_file());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn verify_rejects_missing_duplicate_and_mixed_chunks() {
        let (p, supplied, root) = fixture();
        // Missing chunk 1.
        let err = verify_chunks(&p, vec![supplied[0].clone()])
            .unwrap_err()
            .to_string();
        assert!(err.contains("chunk 1 is missing"), "{err}");
        assert!(err.contains("frames 3-5"), "{err}");
        // Duplicate chunk 0.
        let err = verify_chunks(
            &p,
            vec![
                supplied[0].clone(),
                supplied[0].clone(),
                supplied[1].clone(),
            ],
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("chunk 0 was supplied more than once"), "{err}");
        // Mixed-version frames: wrong plan hash.
        let mut foreign = supplied[1].clone();
        foreign.1.plan_hash = "b".repeat(64);
        let err = verify_chunks(&p, vec![supplied[0].clone(), foreign])
            .unwrap_err()
            .to_string();
        assert!(err.contains("does not belong to this plan"), "{err}");
        assert!(err.contains("must not be mixed"), "{err}");
        // Project changed after planning.
        let mut changed = supplied[1].clone();
        changed.1.project_sha256 = "c".repeat(64);
        let err = verify_chunks(&p, vec![supplied[0].clone(), changed])
            .unwrap_err()
            .to_string();
        assert!(err.contains("project changed after planning"), "{err}");
        // Wrong dimensions in manifest.
        let mut wrong_dims = supplied[1].clone();
        wrong_dims.1.width = 1280;
        let err = verify_chunks(&p, vec![supplied[0].clone(), wrong_dims])
            .unwrap_err()
            .to_string();
        assert!(err.contains("1280x2"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn verify_rejects_missing_and_corrupt_frames() {
        let (p, supplied, root) = fixture();
        // Delete frame 4's file.
        std::fs::remove_file(supplied[1].0.join(frame_file_name(4))).unwrap();
        let err = verify_chunks(&p, supplied.clone()).unwrap_err().to_string();
        assert!(err.contains("frame 4 of chunk 1 is missing"), "{err}");
        let _ = std::fs::remove_dir_all(&root);

        // Corrupt frame 1 (same length, different bytes -> hash).
        let (p, supplied, root) = fixture();
        let path = supplied[0].0.join(frame_file_name(1));
        let mut bytes = std::fs::read(&path).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xFF;
        std::fs::write(&path, &bytes).unwrap();
        let err = verify_chunks(&p, supplied).unwrap_err().to_string();
        assert!(err.contains("frame 1 of chunk 0"), "{err}");
        assert!(err.contains("sha256"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn manifest_serde_roundtrip() {
        let (_p, supplied, root) = fixture();
        let manifest = &supplied[0].1;
        let json = serde_json::to_string(manifest).unwrap();
        let back: ChunkManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(&back, manifest);
        let _ = std::fs::remove_dir_all(&root);
    }
}

// Local-first external substitutes wave
// (docs/mega/local-first-wave.md): loopback telemetry/
// crash collector, artifact backends, signed local
// marketplace index, share/review/webhook/job API
// server, offline versioned docs bundle.
pub mod local_first;
