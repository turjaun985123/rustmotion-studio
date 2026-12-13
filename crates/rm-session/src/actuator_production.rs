//! Phase D writer 2: production/proof actuators
//! (`schedule_delivery`, `record_proof_claim`). A delivery is
//! scheduled with its chunk plan materialized for an encoder
//! host; a proof claim is recorded only with its required
//! evidence kinds present. Neither claims work was done.

use serde_json::{json, Value};

use crate::actuator_common::{
    blocked, effect_obj, req_str, req_str_array, req_u64, DeliveryChunk, DeliveryState,
    EffectActuation, Inverse, PackState, ProofClaimState,
};
use crate::SessionResult;
use rm_audio::pack_audio_qa::loudness_target;
use rm_core::proof_manifest::{required_evidence, ClaimKind, EvidenceKind};
use rm_encoding::pack_delivery::social_renditions;
use rm_encoding::pack_schedule_cost::chunk_plan;

pub fn schedule_delivery(
    effect: &Value,
    state: &mut PackState,
    digest: &str,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(
        effect,
        &[
            "platform",
            "total_frames",
            "fps",
            "chunk_frames",
            "chunk_count",
        ],
    )?;
    let platform = req_str(obj, "platform")?.to_string();
    let total_frames = req_u64(obj, "total_frames")?;
    if total_frames == 0 {
        return Err(blocked("delivery total_frames must be > 0"));
    }
    let fps = req_u64(obj, "fps")?;
    if fps == 0 || fps > 240 {
        return Err(blocked("delivery fps must be in 1..=240"));
    }
    let known = social_renditions(fps as u32)
        .iter()
        .any(|r| r.platform == platform)
        || loudness_target(&platform).is_some();
    if !known {
        return Err(blocked(format!("unknown delivery platform '{platform}'")));
    }
    let chunk_frames = req_u64(obj, "chunk_frames")?;
    if chunk_frames == 0 {
        return Err(blocked("delivery chunk_frames must be > 0"));
    }
    let chunks: Vec<DeliveryChunk> = chunk_plan(total_frames, chunk_frames)
        .into_iter()
        .map(|c| DeliveryChunk {
            index: c.index,
            start_frame: c.start_frame,
            frame_count: c.frame_count,
        })
        .collect();
    if req_u64(obj, "chunk_count")? != chunks.len() as u64 {
        return Err(blocked(
            "delivery chunk_count does not match its chunk plan",
        ));
    }
    let covered: u64 = chunks.iter().map(|c| c.frame_count).sum();
    if covered != total_frames {
        return Err(blocked("delivery chunk plan does not cover total_frames"));
    }
    let delivery_id = format!("delivery-{digest}");
    let inverse = Inverse::RemoveDelivery {
        delivery_id: delivery_id.clone(),
    };
    if state
        .deliveries
        .iter()
        .any(|d| d.delivery_id == delivery_id)
    {
        return Ok(EffectActuation::noop(
            "schedule_delivery",
            json!({"delivery_id": delivery_id, "reason": "already scheduled"}),
            inverse,
        ));
    }
    let chunk_count = chunks.len();
    state.deliveries.push(DeliveryState {
        delivery_id: delivery_id.clone(),
        platform: platform.clone(),
        total_frames,
        fps,
        chunk_frames,
        chunks,
        status: "scheduled".to_string(),
    });
    Ok(EffectActuation::applied(
        "schedule_delivery",
        json!({
            "delivery_id": delivery_id,
            "platform": platform,
            "total_frames": total_frames,
            "chunk_count": chunk_count,
            "status": "scheduled",
        }),
        inverse,
    ))
}

fn parse_claim_kind(text: &str) -> SessionResult<ClaimKind> {
    match text {
        "render_output" => Ok(ClaimKind::RenderOutput),
        "wave_close" => Ok(ClaimKind::WaveClose),
        "release" => Ok(ClaimKind::Release),
        "performance" => Ok(ClaimKind::Performance),
        "compatibility" => Ok(ClaimKind::Compatibility),
        "acceptance_demo" => Ok(ClaimKind::AcceptanceDemo),
        other => Err(blocked(format!("unknown claim_kind '{other}'"))),
    }
}

fn evidence_name(kind: EvidenceKind) -> String {
    // Same Debug-to-snake_case mapping the handler uses.
    let debug = format!("{kind:?}");
    let mut out = String::new();
    for (i, c) in debug.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

pub fn record_proof_claim(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["claim_kind", "claim", "evidence"])?;
    let claim_kind_text = req_str(obj, "claim_kind")?.to_string();
    let claim_kind = parse_claim_kind(&claim_kind_text)?;
    let claim = req_str(obj, "claim")?.to_string();
    let evidence = req_str_array(obj, "evidence")?;
    let missing: Vec<String> = required_evidence(claim_kind)
        .into_iter()
        .map(evidence_name)
        .filter(|name| !evidence.iter().any(|held| held == name))
        .collect();
    if !missing.is_empty() {
        return Err(blocked(format!(
            "claim lacks required evidence: {}",
            missing.join(", ")
        )));
    }
    let record = ProofClaimState {
        claim_kind: claim_kind_text,
        claim,
        evidence,
    };
    let inverse = Inverse::RemoveProofClaim {
        claim: record.clone(),
    };
    if state.proof_claims.contains(&record) {
        return Ok(EffectActuation::noop(
            "record_proof_claim",
            json!({"claim_kind": record.claim_kind, "reason": "already recorded"}),
            inverse,
        ));
    }
    let detail = json!({
        "claim_kind": record.claim_kind,
        "evidence_count": record.evidence.len(),
    });
    state.proof_claims.push(record);
    Ok(EffectActuation::applied(
        "record_proof_claim",
        detail,
        inverse,
    ))
}

#[cfg(test)]
mod tests {
    use crate::actuator_common::test_support::record_for;
    use crate::actuator_common::{apply_record, commit_undo, PackState};
    use serde_json::json;

    #[test]
    fn delivery_schedule_materializes_chunks() {
        let record = record_for(
            "production_delivery_apply",
            json!({
                "platform": "youtube",
                "total_frames": 300,
                "fps": 30,
                "workers": 2,
                "confirm_delivery": true,
            }),
        );
        let mut state = PackState::default();
        let out = apply_record(&mut state, &record, None).unwrap();
        assert_eq!(out.outcomes[0].detail["status"], "scheduled");
        let delivery = &state.deliveries[0];
        let covered: u64 = delivery.chunks.iter().map(|c| c.frame_count).sum();
        assert_eq!(covered, 300);
        commit_undo(&mut state).unwrap();
        assert!(state.deliveries.is_empty());
    }

    #[test]
    fn proof_claim_needs_evidence() {
        let inspect = crate::cmdpack_index::handle(
            "proof_claim_inspect",
            &json!({"claim_kind": "wave_close", "evidence": []}),
        )
        .unwrap();
        let required = inspect["report"]["required_evidence"].clone();
        let record = record_for(
            "proof_claim_apply",
            json!({"claim_kind": "wave_close", "claim": "wave done", "evidence": required}),
        );
        let mut state = PackState::default();
        apply_record(&mut state, &record, None).unwrap();
        assert_eq!(state.proof_claims.len(), 1);
        assert_eq!(state.proof_claims[0].claim_kind, "wave_close");
    }
}
