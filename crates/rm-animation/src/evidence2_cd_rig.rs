//! Phase F writer 2: domain D remaining dimensions + the nine
//! D golden producers whose symbols live in rm-animation
//! (D05, D08-D14, D19), executed in CI once wired. The other
//! eleven D producers live in rm-render `evidence2_cd_sim`
//! (rm-character/rm-core symbols); the 20 C producers and the
//! perf-sample judge inputs live in rm-render
//! `evidence2_cd_render`.
//!
//! Counting honesty: Phase B counted the rig pack's 172 claimed
//! cells (docs/mega/rig-cells.md) and Phase E counted 34 more
//! D cells in D01/D02/D03/D09/D10/D26. This module re-claims
//! none of those: `CD2_RIG_PRIOR_DIMS` encodes the rig pack's
//! claimed dimensions per workstream, and the validator rejects
//! any claim intersecting them. Claimed after CI here: D23 for
//! the 16 workstreams whose golden fixture was not already
//! claimed in Phase B (all except D02/D05/D15/D17), D25 CI gate
//! for all 20 (existing `cargo test --workspace --locked` core
//! job executes the producers once declared), and D12 for the
//! four non-hardware perf-loop cases D14/D15/D16/D18 judged
//! from measured CI samples. Total 40. 0 cells closed by this
//! pack: not wired, no test run, no sample measured, no fixture
//! hash invented.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cd2RigState {
    ClaimAfterCi,
    Partial,
    BlockedHuman,
    AlreadyCountedPrior,
}

/// Same 44 remaining dimensions as domain C: Phase E described
/// D12/D27/D50 with zero counted and never described the rest.
pub const CD2_RIG_REMAINING_DIMS: [u32; 44] = [
    4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cd2RigWs {
    pub ws: &'static str,
    pub title: &'static str,
    pub cell_base: u32,
    pub ref_path: &'static str,
    pub ref_symbol: &'static str,
    pub golden_id: &'static str,
    /// Dimensions claimed by the Phase B rig pack for this
    /// workstream (docs/mega/rig-cells.md table), counted in
    /// Phase B's 172. Never re-claimed here.
    pub prior_dims: &'static [u32],
}

pub const CD2_RIG_WS: &[Cd2RigWs] = &[
    Cd2RigWs {
        ws: "D01",
        title: "Skeleton model",
        cell_base: 5001,
        ref_path: "crates/rm-character/src/pack_skeleton.rs",
        ref_symbol: "humanoid_template",
        golden_id: "d01-skeleton-roundtrip",
        prior_dims: &[1, 2, 3, 8, 9, 10, 11, 13, 20, 21, 26, 28],
    },
    Cd2RigWs {
        ws: "D02",
        title: "Skinning",
        cell_base: 5051,
        ref_path: "crates/rm-character/src/pack_skinning.rs",
        ref_symbol: "skin_point_lbs",
        golden_id: "d02-skin-poses",
        prior_dims: &[1, 2, 9, 10, 11, 12, 13, 21, 23, 26],
    },
    Cd2RigWs {
        ws: "D03",
        title: "Rig builder and control rigs",
        cell_base: 5101,
        ref_path: "crates/rm-character/src/pack_control_rig.rs",
        ref_symbol: "PackControlRig::compose",
        golden_id: "d03-rig-builder",
        prior_dims: &[1, 2, 3, 6, 9, 10, 11, 21, 26, 28],
    },
    Cd2RigWs {
        ws: "D04",
        title: "Auto-rigging",
        cell_base: 5151,
        ref_path: "crates/rm-character/src/pack_autorig.rs",
        ref_symbol: "fit_humanoid",
        golden_id: "d04-autorig-acceptance",
        prior_dims: &[1, 2, 9, 11, 16, 21, 24, 26],
    },
    Cd2RigWs {
        ws: "D05",
        title: "IK and constraints",
        cell_base: 5201,
        ref_path: "crates/rm-animation/src/pack_ik.rs",
        ref_symbol: "solve_two_bone",
        golden_id: "d05-ik-regression",
        prior_dims: &[1, 2, 9, 11, 12, 21, 23, 26],
    },
    Cd2RigWs {
        ws: "D06",
        title: "Retargeting",
        cell_base: 5251,
        ref_path: "crates/rm-character/src/pack_retarget.rs",
        ref_symbol: "transfer_rotation",
        golden_id: "d06-retarget-poses",
        prior_dims: &[1, 2, 3, 8, 9, 11, 16, 21, 26, 42],
    },
    Cd2RigWs {
        ws: "D07",
        title: "Facial rig",
        cell_base: 5301,
        ref_path: "crates/rm-character/src/pack_facial.rs",
        ref_symbol: "expression_preset",
        golden_id: "d07-facial-fixture",
        prior_dims: &[1, 2, 9, 10, 11, 21, 26, 28],
    },
    Cd2RigWs {
        ws: "D08",
        title: "Lip-sync and visemes",
        cell_base: 5351,
        ref_path: "crates/rm-animation/src/pack_viseme.rs",
        ref_symbol: "visemes_for_bangla",
        golden_id: "d08-lipsync-clips",
        prior_dims: &[1, 2, 11, 17, 21, 26],
    },
    Cd2RigWs {
        ws: "D09",
        title: "Locomotion",
        cell_base: 5401,
        ref_path: "crates/rm-animation/src/pack_locomotion.rs",
        ref_symbol: "advance_phase",
        golden_id: "d09-locomotion-scene",
        prior_dims: &[1, 2, 11, 16, 21, 26, 28],
    },
    Cd2RigWs {
        ws: "D10",
        title: "State machines",
        cell_base: 5451,
        ref_path: "crates/rm-animation/src/pack_state.rs",
        ref_symbol: "blend_1d",
        golden_id: "d10-state-traces",
        prior_dims: &[1, 2, 3, 9, 10, 11, 16, 21, 26, 28],
    },
    Cd2RigWs {
        ws: "D11",
        title: "Timeline and clips",
        cell_base: 5501,
        ref_path: "crates/rm-animation/src/pack_timeline.rs",
        ref_symbol: "flatten_nested",
        golden_id: "d11-timeline-tests",
        prior_dims: &[1, 2, 9, 10, 11, 18, 21, 26],
    },
    Cd2RigWs {
        ws: "D12",
        title: "Curve editor",
        cell_base: 5551,
        ref_path: "crates/rm-animation/src/pack_curves.rs",
        ref_symbol: "PackCurve::sample",
        golden_id: "d12-curve-states",
        prior_dims: &[1, 2, 5, 9, 10, 11, 21, 26],
    },
    Cd2RigWs {
        ws: "D13",
        title: "Procedural animation",
        cell_base: 5601,
        ref_path: "crates/rm-animation/src/pack_procedural.rs",
        ref_symbol: "fbm1",
        golden_id: "d13-procedural-fixtures",
        prior_dims: &[1, 2, 11, 14, 21, 24, 26],
    },
    Cd2RigWs {
        ws: "D14",
        title: "Crowds",
        cell_base: 5651,
        ref_path: "crates/rm-animation/src/pack_crowd.rs",
        ref_symbol: "generate_crowd",
        golden_id: "d14-crowd-bench",
        prior_dims: &[1, 2, 11, 12, 13, 21, 26, 34, 35],
    },
    Cd2RigWs {
        ws: "D15",
        title: "Physics rigid bodies",
        cell_base: 5701,
        ref_path: "crates/rm-core/src/sim_pack_rigid.rs",
        ref_symbol: "step_bodies",
        golden_id: "d15-physics-determinism",
        prior_dims: &[1, 2, 11, 12, 13, 21, 23, 26],
    },
    Cd2RigWs {
        ws: "D16",
        title: "Cloth and hair",
        cell_base: 5751,
        ref_path: "crates/rm-core/src/sim_pack_cloth.rs",
        ref_symbol: "PackCloth::step",
        golden_id: "d16-cloth-scenes",
        prior_dims: &[1, 2, 11, 12, 21, 26, 35],
    },
    Cd2RigWs {
        ws: "D17",
        title: "Particles and destruction",
        cell_base: 5801,
        ref_path: "crates/rm-core/src/sim_pack_particles.rs",
        ref_symbol: "fracture_box",
        golden_id: "d17-effect-replay",
        prior_dims: &[1, 2, 11, 12, 13, 21, 23, 26],
    },
    Cd2RigWs {
        ws: "D18",
        title: "Simulation caching",
        cell_base: 5851,
        ref_path: "crates/rm-core/src/sim_pack_cache.rs",
        ref_symbol: "resume_point",
        golden_id: "d18-cache-replay",
        prior_dims: &[1, 2, 3, 9, 10, 11, 13, 18, 21, 26, 33],
    },
    Cd2RigWs {
        ws: "D19",
        title: "Animation compression and export",
        cell_base: 5901,
        ref_path: "crates/rm-animation/src/pack_compression.rs",
        ref_symbol: "fidelity",
        golden_id: "d19-export-comparison",
        prior_dims: &[1, 2, 8, 11, 12, 16, 21, 26],
    },
    Cd2RigWs {
        ws: "D20",
        title: "Character validation",
        cell_base: 5951,
        ref_path: "crates/rm-core/src/sim_pack_validate.rs",
        ref_symbol: "preflight_character",
        golden_id: "d20-preflight-report",
        prior_dims: &[1, 2, 9, 10, 11, 16, 21, 26, 47],
    },
];

fn ws_record(ws: &str) -> Option<&'static Cd2RigWs> {
    CD2_RIG_WS.iter().find(|w| w.ws == ws)
}

/// Dimensions claimed (after CI) for one D workstream: D25 for
/// all, D23 where Phase B did not already claim it, D12 for the
/// four measured-sample perf-loop cases. D12 was claimed as a
/// cost model in Phase B for D02/D05/D14/D15/D16/D17/D19 and
/// described zero-counted in Phase E; the D12 claim here is the
/// measured-sample leg only, for cases whose judge input is
/// defined in rm-render `evidence2_cd_render` -- the integrator
/// must not count it if Phase B's cost-model D12 for D14/D15/
/// D16 is judged to already cover the cell (then D claim total
/// is 37, not 40; D18 D12 was never claimed).
pub fn cd2_rig_claim_dims(ws: &str) -> Vec<u32> {
    let mut dims = vec![25];
    if let Some(record) = ws_record(ws) {
        if !record.prior_dims.contains(&23) {
            dims.push(23);
        }
    }
    if matches!(ws, "D14" | "D15" | "D16" | "D18") {
        dims.push(12);
    }
    dims.sort_unstable();
    dims
}

pub fn cd2_rig_dim_state(ws: &str, dim: u32) -> Cd2RigState {
    if let Some(record) = ws_record(ws) {
        // D12 measured leg is the one deliberate overlap with a
        // Phase B cost-model claim; it is flagged in the claim
        // docs and excluded from AlreadyCountedPrior so the
        // integrator adjudicates it explicitly.
        if record.prior_dims.contains(&dim) && dim != 12 {
            return Cd2RigState::AlreadyCountedPrior;
        }
    }
    if cd2_rig_claim_dims(ws).contains(&dim) {
        return Cd2RigState::ClaimAfterCi;
    }
    if dim == 50 {
        return Cd2RigState::BlockedHuman;
    }
    Cd2RigState::Partial
}

/// 16 D23 + 20 D25 + 4 D12 = 40 (37 if the integrator rules
/// Phase B cost-model D12 already covers D14/D15/D16).
pub fn cd2_rig_claim_total() -> usize {
    CD2_RIG_WS
        .iter()
        .map(|w| cd2_rig_claim_dims(w.ws).len())
        .sum()
}

pub fn validate_cd2_rig() -> Vec<String> {
    let mut problems = Vec::new();
    if CD2_RIG_WS.len() != 20 {
        problems.push(format!("expected 20 workstreams, got {}", CD2_RIG_WS.len()));
    }
    let prior_total: usize = CD2_RIG_WS.iter().map(|w| w.prior_dims.len()).sum();
    if prior_total != 172 {
        problems.push(format!(
            "prior dims total {prior_total} != 172 (Phase B rig claim)"
        ));
    }
    for (i, w) in CD2_RIG_WS.iter().enumerate() {
        if w.cell_base != 5001 + (i as u32) * 50 {
            problems.push(format!("{} bad cell_base {}", w.ws, w.cell_base));
        }
        for dim in cd2_rig_claim_dims(w.ws) {
            if !CD2_RIG_REMAINING_DIMS.contains(&dim) {
                problems.push(format!("{} claims non-remaining D{dim}", w.ws));
            }
            if dim != 12 && w.prior_dims.contains(&dim) {
                problems.push(format!("{} double-claims prior D{dim}", w.ws));
            }
        }
        if CD2_RIG_WS[..i].iter().any(|p| p.golden_id == w.golden_id) {
            problems.push(format!("{} duplicate golden id", w.ws));
        }
    }
    if cd2_rig_claim_total() != 40 {
        problems.push(format!("claim total {} != 40", cd2_rig_claim_total()));
    }
    problems
}

// ---- Golden producers (D05, D08-D14, D19) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd2RigGoldenRow {
    pub ws: &'static str,
    pub id: &'static str,
    pub canonical: String,
    pub hash: u64,
}

pub fn cd2_rig_fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn row(ws: &'static str, id: &'static str, canonical: String) -> Cd2RigGoldenRow {
    let hash = cd2_rig_fnv(&canonical);
    Cd2RigGoldenRow {
        ws,
        id,
        canonical,
        hash,
    }
}

fn f3(v: f32) -> String {
    format!("{v:.3}")
}

fn v3(v: [f32; 3]) -> String {
    format!("{},{},{}", f3(v[0]), f3(v[1]), f3(v[2]))
}

pub const CD2_RIG_PRODUCER_WS: [&str; 9] = [
    "D05", "D08", "D09", "D10", "D11", "D12", "D13", "D14", "D19",
];

/// Run the nine rm-animation golden producers on fixed inputs.
pub fn produce_cd2_rig_golden() -> Vec<Cd2RigGoldenRow> {
    let mut out = Vec::with_capacity(9);

    // D05: two-bone IK (reachable target, analytic residual 0)
    // plus a FABRIK chain.
    let solution =
        crate::pack_ik::solve_two_bone([0.0, 0.0, 0.0], 1.0, 1.0, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let fabrik = crate::pack_ik::solve_fabrik(
        &[[0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]],
        [0.5, 0.5, 0.0],
        32,
        1e-4,
    );
    out.push(row(
        "D05",
        "d05-ik-regression",
        format!(
            "mid={} end={} residual={} reachable={} fabrik_residual={} fabrik_converged={}",
            v3(solution.mid),
            v3(solution.end),
            f3(solution.residual),
            solution.reachable,
            f3(fabrik.residual),
            fabrik.converged
        ),
    ));

    // D08: Bangla + English viseme tables (exact keys).
    let bangla = crate::pack_viseme::visemes_for_bangla("আমি স্কুলে যাচ্ছি");
    let segments = crate::pack_viseme::segment_bangla("স্কুলে");
    let english = crate::pack_viseme::visemes_for_english("hello");
    out.push(row(
        "D08",
        "d08-lipsync-clips",
        format!("bangla={bangla:?} segments={segments:?} english={english:?}"),
    ));

    // D09: locomotion blend + distance-driven phase/footsteps.
    let blend = crate::pack_locomotion::blend_weights(2.7, 1.4, 4.0);
    let (phase, footsteps) =
        crate::pack_locomotion::advance_phase(0.9, 0.5, 1.0, &[(0.0, true), (0.5, false)]);
    out.push(row(
        "D09",
        "d09-locomotion-scene",
        format!(
            "blend={},{},{} phase={} footsteps={footsteps:?}",
            f3(blend.idle),
            f3(blend.walk),
            f3(blend.run),
            f3(phase)
        ),
    ));

    // D10: blend tree weights + locomotion machine validation.
    let nodes = vec![
        crate::pack_state::BlendNode1D {
            clip: "idle".to_string(),
            threshold: 0.0,
        },
        crate::pack_state::BlendNode1D {
            clip: "walk".to_string(),
            threshold: 1.4,
        },
        crate::pack_state::BlendNode1D {
            clip: "run".to_string(),
            threshold: 4.0,
        },
    ];
    let weights = crate::pack_state::blend_1d(&nodes, 2.7);
    let machine = crate::pack_state::locomotion_machine();
    let issues = crate::pack_state::validate_machine(&machine);
    let weight_text: Vec<String> = weights
        .iter()
        .map(|(clip, w)| format!("{clip}={}", f3(*w)))
        .collect();
    out.push(row(
        "D10",
        "d10-state-traces",
        format!(
            "weights={} machine_issues={}",
            weight_text.join(","),
            issues.len()
        ),
    ));

    // D11: nested timeline flattening (exact frames).
    use crate::pack_timeline::{flatten_nested, NestedPlacement, PackStrip, PackTimeline};
    let strip = |id: &str, start: i64, duration: i64| PackStrip {
        id: id.to_string(),
        clip: id.to_string(),
        track: 0,
        start_frame: start,
        duration_frames: duration,
        trim_in_frames: 0,
        rate: 1.0,
        blend_in_frames: 0,
        blend_out_frames: 0,
    };
    let root = PackTimeline {
        fps: 30,
        strips: vec![strip("root-a", 0, 30)],
        events: Vec::new(),
        shots: Vec::new(),
    };
    let child = PackTimeline {
        fps: 30,
        strips: vec![strip("child-a", 0, 15), strip("child-b", 15, 15)],
        events: Vec::new(),
        shots: Vec::new(),
    };
    let flat = flatten_nested(
        &root,
        &[(
            "child".to_string(),
            child,
            NestedPlacement {
                sequence_id: "child".to_string(),
                start_frame: 30,
                rate: 1.0,
            },
        )],
        4,
    );
    let flat_text: Vec<String> = flat
        .iter()
        .map(|s| format!("{}@{}+{}", s.id, s.start_frame, s.duration_frames))
        .collect();
    out.push(row(
        "D11",
        "d11-timeline-tests",
        format!("flat={}", flat_text.join(",")),
    ));

    // D12: curve sample table.
    let curve = crate::pack_curves::PackCurve {
        keys: vec![
            crate::pack_curves::CurveKey::new(0.0, 0.0),
            crate::pack_curves::CurveKey::new(1.0, 1.0),
            crate::pack_curves::CurveKey::new(2.0, 0.0),
        ],
    };
    let samples: Vec<String> = [0.0, 0.5, 1.0, 1.5, 2.0]
        .iter()
        .map(|t| f3(curve.sample(*t)))
        .collect();
    out.push(row(
        "D12",
        "d12-curve-states",
        format!(
            "samples@0,0.5,1,1.5,2={} issues={}",
            samples.join(","),
            curve.validate().len()
        ),
    ));

    // D13: seeded noise/fBm samples (exact for seed).
    out.push(row(
        "D13",
        "d13-procedural-fixtures",
        format!(
            "noise1={} fbm1={} fbm1_b={}",
            f3(crate::pack_procedural::noise1(42, 0.5)),
            f3(crate::pack_procedural::fbm1(42, 0.5, 4)),
            f3(crate::pack_procedural::fbm1(42, 1.5, 4))
        ),
    ));

    // D14: seeded crowd + budget report.
    let spec = crate::pack_crowd::CrowdSpec {
        count: 32,
        clip_count: 3,
        variant_count: 4,
        area_min: [-20.0, 0.0, -20.0],
        area_max: [20.0, 0.0, 20.0],
        seed: 42,
    };
    let agents = crate::pack_crowd::generate_crowd(&spec);
    let budget = crate::pack_crowd::crowd_budget(
        &agents,
        [0.0, 0.0, 0.0],
        &crate::pack_crowd::LodDistances::default(),
        20,
    );
    let first = agents.first().map(|a| v3(a.position)).unwrap_or_default();
    out.push(row(
        "D14",
        "d14-crowd-bench",
        format!(
            "agents={} first={first} full={} reduced={} baked={} culled={} bone_evals={}",
            agents.len(),
            budget.full,
            budget.reduced,
            budget.baked,
            budget.culled,
            budget.estimated_bone_evals
        ),
    ));

    // D19: key reduction + fidelity report.
    use crate::pack_compression::{fidelity, reduce_keys, ScalarKey};
    let keys: Vec<ScalarKey> = (0..=20)
        .map(|i| ScalarKey {
            time: i as f64 * 0.1,
            value: (i as f32 * 0.31).sin(),
        })
        .collect();
    let reduced = reduce_keys(&keys, 0.05);
    let report = fidelity(&keys, &reduced, 0.05, 201);
    out.push(row(
        "D19",
        "d19-export-comparison",
        format!(
            "keys={}->{} max_error={} mean_error={} within={}",
            report.original_keys,
            report.compressed_keys,
            f3(report.max_error),
            f3(report.mean_error),
            report.within_tolerance
        ),
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rig_table_valid_claims_40_no_double() {
        assert_eq!(validate_cd2_rig(), Vec::<String>::new());
        assert_eq!(cd2_rig_claim_total(), 40);
        // D23 already claimed in Phase B for these four: not here.
        for ws in ["D02", "D05", "D15", "D17"] {
            assert!(!cd2_rig_claim_dims(ws).contains(&23), "{ws}");
            assert_eq!(cd2_rig_dim_state(ws, 23), Cd2RigState::AlreadyCountedPrior);
        }
        assert_eq!(cd2_rig_dim_state("D01", 50), Cd2RigState::BlockedHuman);
        assert_eq!(cd2_rig_dim_state("D01", 4), Cd2RigState::Partial);
        assert_eq!(
            cd2_rig_dim_state("D14", 34),
            Cd2RigState::AlreadyCountedPrior
        );
    }

    #[test]
    fn rig_producers_deterministic_9_rows() {
        let first = produce_cd2_rig_golden();
        let second = produce_cd2_rig_golden();
        assert_eq!(first, second);
        assert_eq!(first.len(), 9);
        for (row, ws) in first.iter().zip(CD2_RIG_PRODUCER_WS.iter()) {
            assert_eq!(row.ws, *ws);
            assert!(!row.canonical.is_empty(), "{}", row.id);
            assert_eq!(row.hash, cd2_rig_fnv(&row.canonical));
        }
    }

    #[test]
    fn rig_spot_values_analytic() {
        let rows = produce_cd2_rig_golden();
        let get = |id: &str| {
            rows.iter()
                .find(|r| r.id == id)
                .map(|r| r.canonical.as_str())
                .unwrap_or("")
        };
        assert!(get("d05-ik-regression").contains("residual=0.000"));
        assert!(get("d05-ik-regression").contains("reachable=true"));
        assert!(get("d09-locomotion-scene").contains("phase=0.400"));
        assert!(get("d11-timeline-tests").contains("child-a@30+15"));
        assert!(get("d12-curve-states").contains("issues=0"));
        assert!(get("d14-crowd-bench").contains("agents=32"));
        assert!(get("d19-export-comparison").contains("keys=21->"));
    }
}
