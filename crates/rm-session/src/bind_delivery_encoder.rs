//! Host binding: delivery encoder plan execution
//! (Phase E writer 4; Plan 3 G15 encoding/finishing,
//! G17 delivery/publishing).
//!
//! Phase D actuators schedule a delivery with its chunk
//! plan materialized in session state
//! (`actuator_production::schedule_delivery`, status
//! `scheduled`) and left "delivery encoder executing chunk
//! plans" as the consuming host. This module executes that
//! plan: it validates the materialized chunks cover
//! `total_frames` contiguously **before** any encoder call,
//! drives an injected [`ChunkEncoder`] chunk by chunk,
//! verifies each receipt echoes the chunk it claims to
//! have encoded, supports resume from previously verified
//! chunks, and only then flips the delivery status —
//! `encoded` when every chunk is verified, `encode_failed`
//! when the encoder stops mid-plan (completed receipts are
//! returned so the caller can resume, never discarded).
//!
//! The encoder is injected IO: the real binding is the
//! `rm-encoding` finishing pipeline (FFmpeg encode +
//! manifest verification) adapted by the integrator to
//! [`ChunkEncoder`]; tests inject a counting/failing fake.
//! This module therefore claims plan execution, receipt
//! verification, and resume discipline — it does not claim
//! any codec ran, any file was written, or any platform
//! accepted an upload. Publishing remains the
//! `pack_delivery` publish gate plus an approved external
//! action, neither of which lives here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::actuator_common::{DeliveryChunk, DeliveryState};

/// What the encoder reports for one chunk. The executor
/// cross-checks `index` / `start_frame` / `frame_count`
/// against the plan; a receipt for the wrong chunk is a
/// failure, not a success to file away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkReceipt {
    pub index: u32,
    pub start_frame: u64,
    pub frame_count: u64,
    /// Encoded byte count; must be > 0.
    pub bytes: u64,
    /// Content digest of the encoded chunk (hex). Shape is
    /// checked (non-empty, even-length hex); the digest
    /// itself is the encoder's claim, verified by whoever
    /// re-reads the artifact.
    pub digest_hex: String,
    /// Output name/path the encoder wrote, for the manifest.
    pub output_name: String,
}

/// Injected encoder IO. One call encodes exactly one
/// planned chunk of one delivery.
pub trait ChunkEncoder {
    fn encode_chunk(
        &mut self,
        delivery: &DeliveryState,
        chunk: &DeliveryChunk,
    ) -> Result<ChunkReceipt, String>;
}

impl<F> ChunkEncoder for F
where
    F: FnMut(&DeliveryState, &DeliveryChunk) -> Result<ChunkReceipt, String>,
{
    fn encode_chunk(
        &mut self,
        delivery: &DeliveryState,
        chunk: &DeliveryChunk,
    ) -> Result<ChunkReceipt, String> {
        self(delivery, chunk)
    }
}

/// Previously verified chunks offered for resume, keyed by
/// chunk index. A resumed chunk is skipped only when its
/// receipt still matches the current plan exactly; a plan
/// that changed under a resume set is refused before any
/// encoding, so stale chunks can never be spliced into a
/// different delivery.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeSet {
    pub verified: BTreeMap<u32, ChunkReceipt>,
}

impl ResumeSet {
    pub fn from_receipts(receipts: impl IntoIterator<Item = ChunkReceipt>) -> Self {
        Self {
            verified: receipts
                .into_iter()
                .map(|receipt| (receipt.index, receipt))
                .collect(),
        }
    }
}

/// Result of executing one delivery plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryReceipt {
    pub delivery_id: String,
    pub platform: String,
    /// `encoded` only when every chunk is verified;
    /// `encode_failed` when the encoder stopped early.
    pub status: String,
    /// All verified receipts (resumed + newly encoded),
    /// sorted by chunk index.
    pub chunks: Vec<ChunkReceipt>,
    pub total_bytes: u64,
    pub encoded_now: usize,
    pub resumed: usize,
    /// Why execution stopped, when `status` is
    /// `encode_failed`.
    pub failure: Option<String>,
}

fn receipt_matches_chunk(receipt: &ChunkReceipt, chunk: &DeliveryChunk) -> bool {
    receipt.index == chunk.index
        && receipt.start_frame == chunk.start_frame
        && receipt.frame_count == chunk.frame_count
}

fn validate_receipt(receipt: &ChunkReceipt, chunk: &DeliveryChunk) -> Result<(), String> {
    if !receipt_matches_chunk(receipt, chunk) {
        return Err(format!(
            "encoder receipt for chunk {} frames {}..{} does not match planned \
             chunk {} frames {}..{}",
            receipt.index,
            receipt.start_frame,
            receipt.start_frame.saturating_add(receipt.frame_count),
            chunk.index,
            chunk.start_frame,
            chunk.start_frame.saturating_add(chunk.frame_count),
        ));
    }
    if receipt.bytes == 0 {
        return Err(format!("encoder receipt for chunk {} has 0 bytes", chunk.index));
    }
    let digest = &receipt.digest_hex;
    if digest.is_empty()
        || digest.len() % 2 != 0
        || !digest.chars().all(|c| c.is_ascii_hexdigit())
    {
        return Err(format!(
            "encoder receipt for chunk {} has a malformed digest",
            chunk.index
        ));
    }
    if receipt.output_name.trim().is_empty() {
        return Err(format!(
            "encoder receipt for chunk {} has no output name",
            chunk.index
        ));
    }
    Ok(())
}

/// Validate a materialized chunk plan before any side
/// effect: non-empty, indexes `0..n` in order, contiguous
/// coverage of `total_frames`, no zero-frame chunks, and
/// chunk sizes honouring `chunk_frames` (only the last
/// chunk may be short).
pub fn validate_plan(delivery: &DeliveryState) -> Result<(), String> {
    if delivery.total_frames == 0 {
        return Err("delivery total_frames must be > 0".to_string());
    }
    if delivery.chunk_frames == 0 {
        return Err("delivery chunk_frames must be > 0".to_string());
    }
    if delivery.chunks.is_empty() {
        return Err("delivery chunk plan is empty".to_string());
    }
    let mut expected_start = 0u64;
    for (position, chunk) in delivery.chunks.iter().enumerate() {
        if chunk.index != position as u32 {
            return Err(format!(
                "chunk at position {position} has index {}",
                chunk.index
            ));
        }
        if chunk.frame_count == 0 {
            return Err(format!("chunk {} has 0 frames", chunk.index));
        }
        if chunk.start_frame != expected_start {
            return Err(format!(
                "chunk {} starts at {}, expected {expected_start} (gap or overlap)",
                chunk.index, chunk.start_frame
            ));
        }
        let is_last = position + 1 == delivery.chunks.len();
        if !is_last && chunk.frame_count != delivery.chunk_frames {
            return Err(format!(
                "chunk {} has {} frames, expected chunk_frames {}",
                chunk.index, chunk.frame_count, delivery.chunk_frames
            ));
        }
        if chunk.frame_count > delivery.chunk_frames {
            return Err(format!(
                "chunk {} exceeds chunk_frames {}",
                chunk.index, delivery.chunk_frames
            ));
        }
        expected_start = expected_start.saturating_add(chunk.frame_count);
    }
    if expected_start != delivery.total_frames {
        return Err(format!(
            "chunk plan covers {expected_start} frames, delivery needs {}",
            delivery.total_frames
        ));
    }
    Ok(())
}

/// Execute a delivery's chunk plan through the injected
/// encoder.
///
/// - Plan or resume-set validation failure: `Err`, the
///   encoder is never called, and `delivery.status` is
///   left untouched (still `scheduled`).
/// - Encoder failure mid-plan: `Ok` receipt with
///   `status = "encode_failed"`, `delivery.status` flipped
///   to `encode_failed`, and every verified receipt so far
///   included for resume. Stops at the first failure —
///   later chunks are not attempted out of order.
/// - Full success: `delivery.status = "encoded"`.
///
/// `progress` is called with `(verified_chunks,
/// total_chunks)` after each chunk settles, resumed chunks
/// included.
pub fn execute_delivery<E>(
    delivery: &mut DeliveryState,
    encoder: &mut E,
    resume: &ResumeSet,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<DeliveryReceipt, String>
where
    E: ChunkEncoder,
{
    validate_plan(delivery)?;
    // Resume receipts must match this exact plan; validate
    // all of them before encoding anything.
    for (index, receipt) in &resume.verified {
        let chunk = delivery
            .chunks
            .get(*index as usize)
            .ok_or_else(|| {
                format!("resume set names chunk {index} outside the plan")
            })?;
        validate_receipt(receipt, chunk)
            .map_err(|e| format!("resume set rejected: {e}"))?;
    }

    let total_chunks = delivery.chunks.len();
    let mut receipts: BTreeMap<u32, ChunkReceipt> = resume.verified.clone();
    let resumed = receipts.len();
    let mut encoded_now = 0usize;
    progress(receipts.len(), total_chunks);

    // Snapshot the plan so the encoder receives a stable
    // delivery view while status flips only at the end.
    let plan: Vec<DeliveryChunk> = delivery.chunks.clone();
    let mut failure: Option<String> = None;
    for chunk in &plan {
        if receipts.contains_key(&chunk.index) {
            continue;
        }
        match encoder.encode_chunk(delivery, chunk) {
            Ok(receipt) => match validate_receipt(&receipt, chunk) {
                Ok(()) => {
                    receipts.insert(chunk.index, receipt);
                    encoded_now += 1;
                    progress(receipts.len(), total_chunks);
                }
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            },
            Err(error) => {
                failure = Some(format!(
                    "encoder failed on chunk {}: {error}",
                    chunk.index
                ));
                break;
            }
        }
    }

    let chunks: Vec<ChunkReceipt> = receipts.into_values().collect();
    let total_bytes = chunks.iter().map(|receipt| receipt.bytes).sum();
    let status = if failure.is_none() && chunks.len() == total_chunks {
        "encoded"
    } else {
        "encode_failed"
    };
    delivery.status = status.to_string();
    Ok(DeliveryReceipt {
        delivery_id: delivery.delivery_id.clone(),
        platform: delivery.platform.clone(),
        status: status.to_string(),
        chunks,
        total_bytes,
        encoded_now,
        resumed,
        failure,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    fn delivery(total_frames: u64, chunk_frames: u64) -> DeliveryState {
        let mut chunks = Vec::new();
        let mut start = 0u64;
        let mut index = 0u32;
        while start < total_frames {
            let frame_count = chunk_frames.min(total_frames - start);
            chunks.push(DeliveryChunk {
                index,
                start_frame: start,
                frame_count,
            });
            start += frame_count;
            index += 1;
        }
        DeliveryState {
            delivery_id: "delivery-test".to_string(),
            platform: "youtube".to_string(),
            total_frames,
            fps: 30,
            chunk_frames,
            chunks,
            status: "scheduled".to_string(),
        }
    }

    fn receipt_for(chunk: &DeliveryChunk) -> ChunkReceipt {
        ChunkReceipt {
            index: chunk.index,
            start_frame: chunk.start_frame,
            frame_count: chunk.frame_count,
            bytes: 1_000 + u64::from(chunk.index),
            digest_hex: "ab".repeat(32),
            output_name: format!("chunk-{}.mp4", chunk.index),
        }
    }

    #[test]
    fn executes_plan_in_order_and_flips_status_encoded() {
        let mut delivery = delivery(300, 100);
        let calls = Rc::new(Cell::new(0usize));
        let seen = calls.clone();
        let mut encoder = move |_: &DeliveryState, chunk: &DeliveryChunk| {
            seen.set(seen.get() + 1);
            Ok(receipt_for(chunk))
        };
        let mut progress = Vec::new();
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |done, total| progress.push((done, total)),
        )
        .unwrap();
        assert_eq!(receipt.status, "encoded");
        assert_eq!(delivery.status, "encoded");
        assert_eq!(receipt.encoded_now, 3);
        assert_eq!(receipt.resumed, 0);
        assert_eq!(receipt.total_bytes, 3_003);
        assert_eq!(calls.get(), 3);
        assert_eq!(progress.last(), Some(&(3, 3)));
    }

    #[test]
    fn resume_skips_verified_chunks() {
        let mut delivery = delivery(300, 100);
        let resume = ResumeSet::from_receipts([receipt_for(&delivery.chunks[0])]);
        let mut encoded_indexes = Vec::new();
        let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| {
            encoded_indexes.push(chunk.index);
            Ok(receipt_for(chunk))
        };
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &resume,
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(encoded_indexes, vec![1, 2]);
        assert_eq!(receipt.resumed, 1);
        assert_eq!(receipt.chunks.len(), 3);
    }

    #[test]
    fn encoder_failure_stops_and_returns_resume_receipts() {
        let mut delivery = delivery(300, 100);
        let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| {
            if chunk.index == 1 {
                Err("ffmpeg exited 1 (injected)".to_string())
            } else {
                Ok(receipt_for(chunk))
            }
        };
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encode_failed");
        assert_eq!(delivery.status, "encode_failed");
        assert_eq!(receipt.chunks.len(), 1);
        assert!(receipt.failure.unwrap().contains("chunk 1"));

        // Resume from the partial receipt completes the plan.
        let resume = ResumeSet::from_receipts(receipt.chunks.clone());
        let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| {
            Ok(receipt_for(chunk))
        };
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &resume,
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encoded");
        assert_eq!(receipt.resumed, 1);
        assert_eq!(receipt.encoded_now, 2);
    }

    #[test]
    fn invalid_plan_or_resume_never_calls_encoder() {
        let calls = Rc::new(Cell::new(0usize));
        let seen = calls.clone();
        let mut encoder = move |_: &DeliveryState, chunk: &DeliveryChunk| {
            seen.set(seen.get() + 1);
            Ok(receipt_for(chunk))
        };
        // Gap in coverage.
        let mut broken = delivery(300, 100);
        broken.chunks[1].start_frame = 150;
        assert!(execute_delivery(
            &mut broken,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {}
        )
        .is_err());
        assert_eq!(broken.status, "scheduled");
        // Resume receipt from a different plan shape.
        let mut delivery = delivery(300, 100);
        let mut stale = receipt_for(&delivery.chunks[0]);
        stale.frame_count = 50;
        let resume = ResumeSet::from_receipts([stale]);
        assert!(execute_delivery(
            &mut delivery,
            &mut encoder,
            &resume,
            &mut |_, _| {}
        )
        .is_err());
        assert_eq!(delivery.status, "scheduled");
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn wrong_or_malformed_receipt_is_failure_not_success() {
        let mut delivery = delivery(200, 100);
        let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| {
            let mut receipt = receipt_for(chunk);
            receipt.digest_hex = "not-hex!".to_string();
            Ok(receipt)
        };
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encode_failed");
        assert!(receipt.chunks.is_empty());

        let mut delivery = delivery(200, 100);
        let mut encoder = |_: &DeliveryState, chunk: &DeliveryChunk| {
            let mut receipt = receipt_for(chunk);
            receipt.index = chunk.index + 9;
            Ok(receipt)
        };
        let receipt = execute_delivery(
            &mut delivery,
            &mut encoder,
            &ResumeSet::default(),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(receipt.status, "encode_failed");
    }
}
