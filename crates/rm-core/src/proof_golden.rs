//! Golden-fixture comparison machinery (Phase A write-all,
//! verification/proof pack).
//!
//! Plan 3 dimensions: D23 (golden fixtures) primary, D21
//! (unit tests) for this module's own tests. Applies across
//! domains A-H: any workstream whose proof is "output did
//! not drift" (render frames C, pose hashes D, subtitle /
//! audio stats G, migration frames G03, editor screenshots
//! E, web frames F) judges through these pure functions.
//!
//! Complement, not duplicate: `tests/golden/stats.json` plus
//! the inline Python in `.github/workflows/ci.yml` is the
//! live golden check today (mean/stddev/block-hash with
//! tolerances mean 3.0, stddev 3.0, hamming 10). This module
//! is the typed Rust model of that same rule so Phase B can
//! replace the inline script with a tested judge, and adds
//! text/manifest and audio goldens plus update discipline.
//! No golden PNGs are committed anywhere; statistics and
//! hashes are the fixture, per existing repo law.
//!
//! Pure logic only: producing frame statistics, rendering,
//! and reading files are producer/CI work.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Tolerances for frame-statistics goldens. Defaults match
/// the committed `tests/golden/stats.json` values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameTolerances {
    pub mean_rgb: f64,
    pub stddev_rgb: f64,
    pub block_hash_max_hamming: u32,
}

impl Default for FrameTolerances {
    fn default() -> Self {
        FrameTolerances {
            mean_rgb: 3.0,
            stddev_rgb: 3.0,
            block_hash_max_hamming: 10,
        }
    }
}

/// One committed golden frame: statistics, never pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoldenFrame {
    /// Stable id, e.g. `fox-dialogue/frame_000150`.
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub mean_rgb: [f64; 3],
    pub stddev_rgb: [f64; 3],
    /// 64-bit block hash as 16 lowercase hex digits.
    pub block_hash: String,
}

/// Freshly measured statistics for the same frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameStats {
    pub width: u32,
    pub height: u32,
    pub mean_rgb: [f64; 3],
    pub stddev_rgb: [f64; 3],
    pub block_hash: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoldenVerdict {
    Pass,
    /// Human-readable drift lines; never empty.
    Fail(Vec<String>),
    /// The comparison itself is ill-formed (bad hash, NaN
    /// statistics, zero dimensions). Distinct from Fail so
    /// CI reports "fixture broken", not "pixels drifted".
    Invalid(Vec<String>),
}

impl GoldenVerdict {
    pub fn is_pass(&self) -> bool {
        matches!(self, GoldenVerdict::Pass)
    }
}

pub fn parse_block_hash(text: &str) -> Option<u64> {
    if text.len() != 16 || !text.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(text, 16).ok()
}

pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

fn stats_problems(label: &str, mean: [f64; 3], stddev: [f64; 3]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, v) in mean.iter().enumerate() {
        if !v.is_finite() || !(0.0..=255.0).contains(v) {
            problems.push(format!("{label} mean_rgb[{i}]={v} outside 0..=255"));
        }
    }
    for (i, v) in stddev.iter().enumerate() {
        if !v.is_finite() || *v < 0.0 {
            problems.push(format!(
                "{label} stddev_rgb[{i}]={v} is negative or non-finite"
            ));
        }
    }
    problems
}

/// Judge one measured frame against its golden. Mirrors the
/// CI Python rule exactly: dimensions exact, per-channel
/// mean/stddev within tolerance, block-hash hamming bounded.
pub fn judge_frame(golden: &GoldenFrame, got: &FrameStats, tol: &FrameTolerances) -> GoldenVerdict {
    let mut invalid = stats_problems("golden", golden.mean_rgb, golden.stddev_rgb);
    invalid.extend(stats_problems("measured", got.mean_rgb, got.stddev_rgb));
    if golden.width == 0 || golden.height == 0 || got.width == 0 || got.height == 0 {
        invalid.push("zero frame dimension".to_string());
    }
    if tol.mean_rgb < 0.0 || tol.stddev_rgb < 0.0 || tol.block_hash_max_hamming > 64 {
        invalid.push("tolerances out of range".to_string());
    }
    let golden_hash = parse_block_hash(&golden.block_hash);
    if golden_hash.is_none() {
        invalid.push(format!(
            "golden block_hash '{}' is not 16 hex digits",
            golden.block_hash
        ));
    }
    if !invalid.is_empty() {
        return GoldenVerdict::Invalid(invalid);
    }
    let mut failures = Vec::new();
    if (got.width, got.height) != (golden.width, golden.height) {
        failures.push(format!(
            "{}: dimensions {}x{} vs golden {}x{}",
            golden.id, got.width, got.height, golden.width, golden.height
        ));
    }
    for channel in 0..3 {
        let mean_delta = (got.mean_rgb[channel] - golden.mean_rgb[channel]).abs();
        if mean_delta > tol.mean_rgb {
            failures.push(format!(
                "{}: mean_rgb[{channel}] {:.2} vs golden {:.2} (delta {:.2} > {:.2})",
                golden.id,
                got.mean_rgb[channel],
                golden.mean_rgb[channel],
                mean_delta,
                tol.mean_rgb
            ));
        }
        let std_delta = (got.stddev_rgb[channel] - golden.stddev_rgb[channel]).abs();
        if std_delta > tol.stddev_rgb {
            failures.push(format!(
                "{}: stddev_rgb[{channel}] {:.2} vs golden {:.2} (delta {:.2} > {:.2})",
                golden.id,
                got.stddev_rgb[channel],
                golden.stddev_rgb[channel],
                std_delta,
                tol.stddev_rgb
            ));
        }
    }
    let hamming = hamming_distance(got.block_hash, golden_hash.unwrap_or(0));
    if hamming > tol.block_hash_max_hamming {
        failures.push(format!(
            "{}: block hash hamming {hamming} > {}",
            golden.id, tol.block_hash_max_hamming
        ));
    }
    if failures.is_empty() {
        GoldenVerdict::Pass
    } else {
        GoldenVerdict::Fail(failures)
    }
}

/// Validate a whole golden set before CI trusts it: unique
/// ids, sane statistics, parseable hashes. Returns every
/// problem, sorted for deterministic reports.
pub fn validate_golden_set(frames: &[GoldenFrame]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for frame in frames {
        if frame.id.trim().is_empty() {
            problems.push("golden frame with empty id".to_string());
        }
        if !seen.insert(frame.id.clone()) {
            problems.push(format!("duplicate golden id '{}'", frame.id));
        }
        if parse_block_hash(&frame.block_hash).is_none() {
            problems.push(format!("{}: block_hash is not 16 hex digits", frame.id));
        }
        for problem in stats_problems(&frame.id, frame.mean_rgb, frame.stddev_rgb) {
            problems.push(problem);
        }
    }
    if frames.is_empty() {
        problems.push("golden set is empty: a gate over nothing proves nothing".to_string());
    }
    problems.sort();
    problems
}

/// Audio golden (G16 / finishing): integrated loudness and
/// true peak with explicit tolerances, e.g. -14 LUFS target.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioGolden {
    pub integrated_lufs: f64,
    pub true_peak_dbtp: f64,
    pub lufs_tolerance: f64,
    pub peak_ceiling_dbtp: f64,
}

pub fn judge_audio(golden: &AudioGolden, got_lufs: f64, got_peak_dbtp: f64) -> GoldenVerdict {
    if !got_lufs.is_finite() || !got_peak_dbtp.is_finite() || golden.lufs_tolerance < 0.0 {
        return GoldenVerdict::Invalid(vec!["non-finite audio measurement".to_string()]);
    }
    let mut failures = Vec::new();
    if (got_lufs - golden.integrated_lufs).abs() > golden.lufs_tolerance {
        failures.push(format!(
            "loudness {got_lufs:.2} LUFS vs golden {:.2} (tolerance {:.2})",
            golden.integrated_lufs, golden.lufs_tolerance
        ));
    }
    if got_peak_dbtp > golden.peak_ceiling_dbtp {
        failures.push(format!(
            "true peak {got_peak_dbtp:.2} dBTP above ceiling {:.2}",
            golden.peak_ceiling_dbtp
        ));
    }
    if failures.is_empty() {
        GoldenVerdict::Pass
    } else {
        GoldenVerdict::Fail(failures)
    }
}

/// Text/manifest golden summary: line-level drift counts
/// after normalizing trailing whitespace and final newline,
/// so manifests, subtitle files and RON snapshots can be
/// golden-compared without byte-noise false failures.
/// Normalization is deliberately minimal and named here;
/// anything stronger would hide real drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextDrift {
    pub added_lines: usize,
    pub removed_lines: usize,
    pub changed_lines: usize,
}

fn normalized_lines(text: &str) -> Vec<&str> {
    text.lines().map(|line| line.trim_end()).collect()
}

pub fn text_drift(golden: &str, got: &str) -> TextDrift {
    let a = normalized_lines(golden);
    let b = normalized_lines(got);
    let common = a.len().min(b.len());
    let mut changed = 0usize;
    for i in 0..common {
        if a[i] != b[i] {
            changed += 1;
        }
    }
    TextDrift {
        added_lines: b.len().saturating_sub(a.len()),
        removed_lines: a.len().saturating_sub(b.len()),
        changed_lines: changed,
    }
}

pub fn judge_text(golden: &str, got: &str, max_changed_lines: usize) -> GoldenVerdict {
    let drift = text_drift(golden, got);
    let total = drift.added_lines + drift.removed_lines + drift.changed_lines;
    if total <= max_changed_lines {
        GoldenVerdict::Pass
    } else {
        GoldenVerdict::Fail(vec![format!(
            "text drift {total} lines (added {}, removed {}, changed {}) exceeds allowance {max_changed_lines}",
            drift.added_lines, drift.removed_lines, drift.changed_lines
        )])
    }
}

/// Golden-update discipline: the committed rule is "update
/// only after visual inspection, in the same commit that
/// intentionally changes pixels". This judge makes that
/// rule checkable instead of tribal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoldenUpdate {
    pub frame_id: String,
    /// The updater states they inspected the new frame.
    pub visually_inspected: bool,
    /// Why pixels intentionally changed; empty is a refusal.
    pub reason: String,
    /// Golden change rides with the pixel-changing commit.
    pub same_commit_as_change: bool,
    /// Old vs new hamming; large jumps need a second look.
    pub hamming_from_previous: u32,
    pub second_reviewer: Option<String>,
}

pub const LARGE_GOLDEN_JUMP_HAMMING: u32 = 20;

pub fn judge_golden_update(update: &GoldenUpdate) -> GoldenVerdict {
    let mut failures = Vec::new();
    if !update.visually_inspected {
        failures.push(format!(
            "{}: golden updated without visual inspection",
            update.frame_id
        ));
    }
    if update.reason.trim().is_empty() {
        failures.push(format!(
            "{}: golden update has no stated reason",
            update.frame_id
        ));
    }
    if !update.same_commit_as_change {
        failures.push(format!(
            "{}: golden update must ride with the commit that changes pixels",
            update.frame_id
        ));
    }
    if update.hamming_from_previous > LARGE_GOLDEN_JUMP_HAMMING && update.second_reviewer.is_none()
    {
        failures.push(format!(
            "{}: hamming jump {} > {LARGE_GOLDEN_JUMP_HAMMING} needs a second reviewer",
            update.frame_id, update.hamming_from_previous
        ));
    }
    if failures.is_empty() {
        GoldenVerdict::Pass
    } else {
        GoldenVerdict::Fail(failures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn golden() -> GoldenFrame {
        GoldenFrame {
            id: "spinning-cube/frame_000015".to_string(),
            width: 640,
            height: 360,
            mean_rgb: [77.413, 86.376, 87.099],
            stddev_rgb: [41.778, 33.323, 18.864],
            block_hash: "0000107effffffff".to_string(),
        }
    }

    fn measured() -> FrameStats {
        FrameStats {
            width: 640,
            height: 360,
            mean_rgb: [77.9, 86.1, 87.4],
            stddev_rgb: [41.5, 33.6, 18.7],
            block_hash: 0x0000_107e_ffff_fffe,
        }
    }

    #[test]
    fn frame_within_tolerances_passes() {
        assert!(judge_frame(&golden(), &measured(), &FrameTolerances::default()).is_pass());
    }

    #[test]
    fn mean_drift_beyond_tolerance_fails_with_named_channel() {
        let mut got = measured();
        got.mean_rgb[1] += 10.0;
        match judge_frame(&golden(), &got, &FrameTolerances::default()) {
            GoldenVerdict::Fail(lines) => {
                assert!(lines.iter().any(|l| l.contains("mean_rgb[1]")), "{lines:?}");
            }
            other => panic!("expected Fail, got {other:?}"),
        }
    }

    #[test]
    fn dimension_mismatch_and_hash_drift_fail() {
        let mut got = measured();
        got.width = 1280;
        got.block_hash = 0xffff_ffff_ffff_ffff;
        match judge_frame(&golden(), &got, &FrameTolerances::default()) {
            GoldenVerdict::Fail(lines) => assert_eq!(lines.len(), 2, "{lines:?}"),
            other => panic!("expected Fail, got {other:?}"),
        }
    }

    #[test]
    fn broken_fixture_is_invalid_not_fail() {
        let mut bad = golden();
        bad.block_hash = "not-hex".to_string();
        bad.mean_rgb[0] = f64::NAN;
        match judge_frame(&bad, &measured(), &FrameTolerances::default()) {
            GoldenVerdict::Invalid(lines) => assert_eq!(lines.len(), 2, "{lines:?}"),
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn golden_set_validation_catches_duplicates_and_empty() {
        assert!(validate_golden_set(&[golden()]).is_empty());
        let dup = validate_golden_set(&[golden(), golden()]);
        assert!(dup.iter().any(|p| p.contains("duplicate")), "{dup:?}");
        assert!(!validate_golden_set(&[]).is_empty());
    }

    #[test]
    fn hamming_and_hash_parsing() {
        assert_eq!(hamming_distance(0, 0), 0);
        assert_eq!(hamming_distance(0, u64::MAX), 64);
        assert_eq!(
            parse_block_hash("0000107effffffff"),
            Some(0x0000_107e_ffff_ffff)
        );
        assert_eq!(parse_block_hash("107e"), None);
        assert_eq!(parse_block_hash("zzzz107effffffff"), None);
    }

    #[test]
    fn audio_golden_judges_loudness_and_peak_ceiling() {
        let audio = AudioGolden {
            integrated_lufs: -14.0,
            true_peak_dbtp: -1.5,
            lufs_tolerance: 0.5,
            peak_ceiling_dbtp: -1.0,
        };
        assert!(judge_audio(&audio, -14.2, -1.4).is_pass());
        assert!(!judge_audio(&audio, -11.0, -1.4).is_pass());
        assert!(!judge_audio(&audio, -14.0, -0.2).is_pass());
        assert!(matches!(
            judge_audio(&audio, f64::INFINITY, -1.0),
            GoldenVerdict::Invalid(_)
        ));
    }

    #[test]
    fn text_drift_ignores_trailing_space_but_counts_real_change() {
        assert!(judge_text("a\nb\n", "a  \nb\n", 0).is_pass());
        let drift = text_drift("a\nb\nc\n", "a\nB\nc\nd\n");
        assert_eq!(
            drift,
            TextDrift {
                added_lines: 1,
                removed_lines: 0,
                changed_lines: 1
            }
        );
        assert!(!judge_text("a\nb\n", "a\nx\n", 0).is_pass());
    }

    #[test]
    fn golden_update_discipline_requires_inspection_reason_same_commit() {
        let good = GoldenUpdate {
            frame_id: "fox-dialogue/frame_000150".to_string(),
            visually_inspected: true,
            reason: "bloom tier change, inspected stills".to_string(),
            same_commit_as_change: true,
            hamming_from_previous: 4,
            second_reviewer: None,
        };
        assert!(judge_golden_update(&good).is_pass());
        let mut lazy = good.clone();
        lazy.visually_inspected = false;
        lazy.reason = String::new();
        lazy.same_commit_as_change = false;
        match judge_golden_update(&lazy) {
            GoldenVerdict::Fail(lines) => assert_eq!(lines.len(), 3, "{lines:?}"),
            other => panic!("expected Fail, got {other:?}"),
        }
    }

    #[test]
    fn large_golden_jump_needs_second_reviewer() {
        let mut update = GoldenUpdate {
            frame_id: "character-walk/frame_000050".to_string(),
            visually_inspected: true,
            reason: "new lighting model".to_string(),
            same_commit_as_change: true,
            hamming_from_previous: 40,
            second_reviewer: None,
        };
        assert!(!judge_golden_update(&update).is_pass());
        update.second_reviewer = Some("reviewer-b".to_string());
        assert!(judge_golden_update(&update).is_pass());
    }
}
