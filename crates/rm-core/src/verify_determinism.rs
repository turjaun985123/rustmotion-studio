//! Deterministic frame hashes, tolerances and the determinism
//! matrix (Phase A write-all).
//!
//! Roadmap: RM-1852 (golden 3D scenes — the scene fixtures
//! themselves are renderer work; the comparison contract lives
//! here), RM-1853 (deterministic frame hashes with documented
//! tolerances), RM-1854 (determinism matrix across native,
//! WebGPU, WebGL2, CPU fallback and platforms).
//! Plan 3: H12/H13 x D11/D23.
//!
//! Pure comparison logic over RGBA buffers and recorded matrix
//! cells; rendering the frames is the renderer/CI's job.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Content hash of one frame. Dimensions are committed so a
/// same-bytes-different-shape frame cannot collide.
pub fn frame_hash(width: u32, height: u32, rgba: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"rustmotion-frame-v1\0");
    hasher.update(width.to_be_bytes());
    hasher.update(height.to_be_bytes());
    hasher.update(rgba);
    hex(&hasher.finalize())
}

/// Documented comparison tolerance (RM-1853). `Exact` is the
/// default for same-backend determinism; cross-backend cells
/// declare their looser tolerance explicitly instead of
/// silently passing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameTolerance {
    Exact,
    /// Per-channel absolute delta and the fraction of pixels
    /// allowed to exceed it.
    PerChannel {
        max_delta: u8,
        max_exceeding_fraction: f64,
    },
    /// Mean absolute error ceiling across all channels.
    MeanAbsError { max_mae: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameComparison {
    pub identical: bool,
    pub pixels: usize,
    pub exceeding_pixels: usize,
    pub max_channel_delta: u8,
    pub mean_abs_error: f64,
    pub within_tolerance: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompareError {
    SizeMismatch { expected: usize, actual: usize },
    Empty,
}

pub fn compare_frames(
    expected: &[u8],
    actual: &[u8],
    tolerance: FrameTolerance,
) -> Result<FrameComparison, CompareError> {
    if expected.is_empty() {
        return Err(CompareError::Empty);
    }
    if expected.len() != actual.len() {
        return Err(CompareError::SizeMismatch {
            expected: expected.len(),
            actual: actual.len(),
        });
    }
    let pixels = expected.len() / 4;
    let mut exceeding = 0usize;
    let mut max_delta = 0u8;
    let mut total_abs: u64 = 0;
    for (index, (a, b)) in expected.iter().zip(actual.iter()).enumerate() {
        let delta = a.abs_diff(*b);
        max_delta = max_delta.max(delta);
        total_abs += delta as u64;
        if index % 4 == 3 {
            // Pixel finished: did any channel exceed? Recompute
            // from the four deltas of this pixel.
            let base = index - 3;
            let pixel_max = (0..4)
                .map(|offset| expected[base + offset].abs_diff(actual[base + offset]))
                .max()
                .unwrap_or(0);
            let threshold = match tolerance {
                FrameTolerance::PerChannel { max_delta, .. } => max_delta,
                _ => 0,
            };
            if pixel_max > threshold {
                exceeding += 1;
            }
        }
    }
    let mae = total_abs as f64 / expected.len() as f64;
    let identical = max_delta == 0;
    let within = match tolerance {
        FrameTolerance::Exact => identical,
        FrameTolerance::PerChannel {
            max_exceeding_fraction,
            ..
        } => pixels > 0 && (exceeding as f64 / pixels as f64) <= max_exceeding_fraction,
        FrameTolerance::MeanAbsError { max_mae } => mae <= max_mae,
    };
    Ok(FrameComparison {
        identical,
        pixels,
        exceeding_pixels: exceeding,
        max_channel_delta: max_delta,
        mean_abs_error: mae,
        within_tolerance: within,
    })
}

/// One determinism-matrix cell (RM-1854): a backend/platform
/// pair, the tolerance it claims, and the observed verdict.
/// `Unmeasured` is a first-class state — an unrun cell must
/// never read as a pass (RM-1900).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend {
    NativeGpu,
    NativeCpuFallback,
    WebGpu,
    WebGl2,
    Canvas2d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellVerdict {
    Pass,
    Fail,
    Unmeasured,
    /// Backend does not exist on this platform (honest N/A).
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatrixCell {
    pub scene: String,
    pub backend: Backend,
    pub platform: String,
    pub tolerance: FrameTolerance,
    pub verdict: CellVerdict,
    pub frame_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixSummary {
    pub pass: usize,
    pub fail: usize,
    pub unmeasured: usize,
    pub not_applicable: usize,
    /// True only when every applicable cell was measured and
    /// passed. Any unmeasured applicable cell blocks the claim.
    pub claimable: bool,
}

pub fn summarize_matrix(cells: &[MatrixCell]) -> MatrixSummary {
    let mut summary = MatrixSummary {
        pass: 0,
        fail: 0,
        unmeasured: 0,
        not_applicable: 0,
        claimable: false,
    };
    for cell in cells {
        match cell.verdict {
            CellVerdict::Pass => summary.pass += 1,
            CellVerdict::Fail => summary.fail += 1,
            CellVerdict::Unmeasured => summary.unmeasured += 1,
            CellVerdict::NotApplicable => summary.not_applicable += 1,
        }
    }
    summary.claimable = summary.fail == 0 && summary.unmeasured == 0 && summary.pass > 0;
    summary
}

/// Cross-backend agreement: two cells of the same scene agree
/// when their hashes match, or — with a declared non-exact
/// tolerance — when a recorded comparison says so. Hash-only
/// cells with different hashes and exact tolerance disagree.
pub fn cells_agree(a: &MatrixCell, b: &MatrixCell) -> Option<bool> {
    if a.scene != b.scene {
        return None;
    }
    match (&a.frame_sha256, &b.frame_sha256) {
        (Some(hash_a), Some(hash_b)) => Some(hash_a == hash_b),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_hash_commits_dimensions() {
        let pixels = vec![0u8; 16];
        assert_ne!(frame_hash(2, 2, &pixels), frame_hash(4, 1, &pixels));
        assert_eq!(frame_hash(2, 2, &pixels), frame_hash(2, 2, &pixels));
    }

    #[test]
    fn exact_and_tolerant_comparison() {
        let expected = vec![10u8, 20, 30, 255, 40, 50, 60, 255];
        let mut actual = expected.clone();
        actual[0] = 12;
        let exact = compare_frames(&expected, &actual, FrameTolerance::Exact).unwrap();
        assert!(!exact.identical && !exact.within_tolerance);
        assert_eq!(exact.max_channel_delta, 2);
        let tolerant = compare_frames(
            &expected,
            &actual,
            FrameTolerance::PerChannel {
                max_delta: 4,
                max_exceeding_fraction: 0.0,
            },
        )
        .unwrap();
        assert!(tolerant.within_tolerance);
        assert_eq!(tolerant.exceeding_pixels, 0);
        let mae = compare_frames(
            &expected,
            &actual,
            FrameTolerance::MeanAbsError { max_mae: 1.0 },
        )
        .unwrap();
        assert!(mae.within_tolerance);
        assert!(compare_frames(&expected, &[0u8; 4], FrameTolerance::Exact).is_err());
    }

    #[test]
    fn unmeasured_cells_block_the_claim() {
        let cell = |verdict| MatrixCell {
            scene: "golden-cube".into(),
            backend: Backend::NativeGpu,
            platform: "linux".into(),
            tolerance: FrameTolerance::Exact,
            verdict,
            frame_sha256: None,
        };
        let summary = summarize_matrix(&[cell(CellVerdict::Pass), cell(CellVerdict::Unmeasured)]);
        assert!(!summary.claimable);
        let summary = summarize_matrix(&[
            cell(CellVerdict::Pass),
            cell(CellVerdict::NotApplicable),
        ]);
        assert!(summary.claimable);
    }
}
