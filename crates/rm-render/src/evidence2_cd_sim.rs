//! Phase F writer 2: domain D golden producers whose real symbols
//! live in rm-character / rm-core (D01-D04, D06, D07, D15-D18,
//! D20), executed in CI from rm-render because rm-animation cannot
//! depend on those crates. The other nine D producers live in
//! rm-animation `evidence2_cd_rig`. Together with the 20 C
//! producers in `evidence2_cd_render`, all 40 Phase E golden
//! producer specs become executable code; the existing CI core
//! job (`cargo test --workspace --locked`) runs them once the
//! integrator declares the modules. 0 cells closed by this pack;
//! no fixture hash is invented here -- canonical strings are
//! produced from fixed inputs and spot values are analytic.

use crate::evidence2_cd_render::{cd2_fnv, Cd2GoldenRow};

fn row(ws: &'static str, id: &'static str, canonical: String) -> Cd2GoldenRow {
    let hash = cd2_fnv(&canonical);
    Cd2GoldenRow {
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

/// Workstreams covered here, in order.
pub const CD2_SIM_WS: [&str; 11] = [
    "D01", "D02", "D03", "D04", "D06", "D07", "D15", "D16", "D17", "D18", "D20",
];

/// Run the 11 character/sim golden producers on fixed inputs.
pub fn produce_cd2_sim_golden() -> Vec<Cd2GoldenRow> {
    let mut out = Vec::with_capacity(11);

    // D01: humanoid template skeleton.
    let skeleton = rm_character::pack_skeleton::humanoid_template();
    out.push(row(
        "D01",
        "d01-skeleton-roundtrip",
        format!(
            "bones={} issues={} bind_height={} hash={:016x}",
            skeleton.bones.len(),
            skeleton.validate().len(),
            f3(skeleton.bind_height()),
            skeleton.content_hash()
        ),
    ));

    // D02: LBS vs DQS on a two-bone blend. Analytic LBS result:
    // 0.25*[0,1,0] + 0.75*[2,1,0] = [1.5,1,0].
    use rm_character::pack_skinning::{
        skin_point_dqs, skin_point_lbs, BoneTransform, Influence, VertexWeights,
    };
    let weights = VertexWeights {
        influences: vec![
            Influence {
                bone: 0,
                weight: 0.25,
            },
            Influence {
                bone: 1,
                weight: 0.75,
            },
        ],
    };
    let bones = [
        BoneTransform::IDENTITY,
        BoneTransform {
            rotation: [0.0, 0.0, 0.0, 1.0],
            translation: [2.0, 0.0, 0.0],
        },
    ];
    out.push(row(
        "D02",
        "d02-skin-poses",
        format!(
            "lbs={} dqs={}",
            v3(skin_point_lbs([0.0, 1.0, 0.0], &weights, &bones)),
            v3(skin_point_dqs([0.0, 1.0, 0.0], &weights, &bones))
        ),
    ));

    // D03: biped control rig composition report.
    let biped = rm_character::pack_control_rig::biped_control_rig();
    let mut composed = rm_character::pack_control_rig::biped_control_rig();
    let conflicts = composed.compose(rm_character::pack_control_rig::quadruped_control_rig());
    out.push(row(
        "D03",
        "d03-rig-builder",
        format!(
            "name={} controls={} chains={} issues={} composed_controls={} conflicts={}",
            biped.name,
            biped.controls.len(),
            biped.ik_chains.len(),
            biped.validate().len(),
            composed.controls.len(),
            conflicts.len()
        ),
    ));

    // D04: auto-rig fit on fixed bounds, no landmarks.
    use rm_character::pack_autorig::{fit_humanoid, Landmarks, MeshBounds};
    let report = fit_humanoid(
        &MeshBounds {
            min: [-0.4, 0.0, -0.2],
            max: [0.4, 1.8, 0.2],
        },
        &Landmarks::default(),
    );
    out.push(row(
        "D04",
        "d04-autorig-acceptance",
        format!(
            "joints={} confidence={} symmetry={} accepted={} guidance={}",
            report.joints.len(),
            f3(report.overall_confidence),
            f3(report.symmetry_error),
            report.accepted,
            report.guidance.len()
        ),
    ));

    // D06: role detection + identity rotation transfer.
    let role = rm_character::pack_retarget::detect_role("LeftArm");
    let transferred = rm_character::pack_retarget::transfer_rotation(
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
    );
    out.push(row(
        "D06",
        "d06-retarget-poses",
        format!(
            "role={:?} transferred={},{},{},{}",
            role.map(|(name, conf)| format!("{name}@{conf:.2}")),
            f3(transferred[0]),
            f3(transferred[1]),
            f3(transferred[2]),
            f3(transferred[3])
        ),
    ));

    // D07: facial preset channel vector.
    let channels = rm_character::pack_facial::standard_channels();
    let happy = rm_character::pack_facial::expression_preset("happy").expect("happy preset exists");
    let mut values: Vec<String> = happy
        .values
        .iter()
        .map(|(id, value)| format!("{id}={}", f3(*value)))
        .collect();
    values.sort();
    out.push(row(
        "D07",
        "d07-facial-fixture",
        format!("channels={} happy={}", channels.len(), values.join(",")),
    ));

    // D15: rigid bodies, fixed steps (sphere resting on plane +
    // falling sphere). Deterministic state after 30 steps.
    use rm_core::sim_pack_rigid::{step_bodies, PackBody, PackCollider, StepConfig};
    let mut bodies = vec![
        PackBody::dynamic(
            1,
            [0.0, 0.25, 0.0],
            PackCollider::Sphere { radius: 0.25 },
            1.0,
        ),
        PackBody::dynamic(
            2,
            [0.5, 1.0, 0.0],
            PackCollider::Sphere { radius: 0.25 },
            1.0,
        ),
        PackBody::dynamic(
            3,
            [0.0, 0.0, 0.0],
            PackCollider::Plane {
                normal: [0.0, 1.0, 0.0],
                offset: 0.0,
            },
            0.0,
        ),
    ];
    let mut contacts = 0usize;
    for _ in 0..30 {
        contacts += step_bodies(&mut bodies, &StepConfig::default()).contacts;
    }
    out.push(row(
        "D15",
        "d15-physics-determinism",
        format!(
            "contacts={contacts} b1={} b2={}",
            v3(bodies[0].position),
            v3(bodies[1].position)
        ),
    ));

    // D16: cloth grid, fixed steps per tier.
    use rm_core::sim_pack_cloth::{ClothTier, PackCloth};
    let mut tier_rows = Vec::new();
    for tier in [ClothTier::Preview, ClothTier::Review, ClothTier::Final] {
        let mut cloth = PackCloth::grid(6, 6, 0.1, [0.0, 1.0, 0.0]);
        for _ in 0..10 {
            cloth.step(1.0 / 60.0, tier, &[]);
        }
        tier_rows.push(format!(
            "{tier:?}:particles={} stretch={}",
            cloth.particle_count(),
            f3(cloth.max_stretch())
        ));
    }
    out.push(row("D16", "d16-cloth-scenes", tier_rows.join(" ")));

    // D17: seeded fracture chunk table. Analytic: 2x2x2 = 8 chunks.
    let chunks = rm_core::sim_pack_particles::fracture_box(
        [0.0, 0.5, 0.0],
        [0.5, 0.5, 0.5],
        [2, 2, 2],
        [0.0, 1.0, 0.0],
        1.0,
        42,
        64,
    );
    let mass: f32 = chunks.iter().map(|c| c.mass).sum();
    out.push(row(
        "D17",
        "d17-effect-replay",
        format!("chunks={} mass={}", chunks.len(), f3(mass)),
    ));

    // D18: sim cache hash chain + resume point.
    use rm_core::sim_pack_cache::{CacheKey, PackSimCache};
    let key = CacheKey {
        scene_hash: 7,
        settings_hash: 11,
        seed: 42,
        fps: 30,
        start_frame: 0,
        end_frame: 2,
    };
    let mut cache = PackSimCache::new(key.clone());
    for frame in 0..3i64 {
        let y = 1.0 - frame as f32 * 0.1;
        cache
            .push_frame(frame, vec![[0.0, y, 0.0], [0.5, y, 0.0]])
            .expect("in-order frames");
    }
    let verified = cache.verify(&key).is_ok();
    let (resume_frame, resume_positions) = cache.resume_point().expect("non-empty cache");
    out.push(row(
        "D18",
        "d18-cache-replay",
        format!(
            "verified={verified} resume_frame={resume_frame} resume_bodies={} bytes={}",
            resume_positions.len(),
            cache.estimated_bytes()
        ),
    ));

    // D20: preflight report on a summary missing roles/weights.
    use rm_core::sim_pack_validate::{preflight_character, CharacterSummary, PreflightBudgets};
    let summary = CharacterSummary {
        name: "fixture".to_string(),
        bone_count: 20,
        max_bone_depth: 6,
        roles_present: vec!["hips".to_string(), "head".to_string()],
        vertex_count: 1000,
        max_influences: 4,
        unweighted_vertices: 3,
        bind_height_m: 1.8,
        ..CharacterSummary::default()
    };
    let report = preflight_character(&summary, &PreflightBudgets::default());
    let codes: Vec<&str> = report.findings.iter().map(|f| f.code.as_str()).collect();
    out.push(row(
        "D20",
        "d20-preflight-report",
        format!(
            "passed={} errors={} warnings={} codes={}",
            report.passed,
            report.errors,
            report.warnings,
            codes.join(",")
        ),
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_producers_deterministic_11_rows() {
        let first = produce_cd2_sim_golden();
        let second = produce_cd2_sim_golden();
        assert_eq!(first, second);
        assert_eq!(first.len(), 11);
        for (row, ws) in first.iter().zip(CD2_SIM_WS.iter()) {
            assert_eq!(row.ws, *ws);
            assert!(!row.canonical.is_empty(), "{}", row.id);
            assert_eq!(row.hash, cd2_fnv(&row.canonical));
        }
    }

    #[test]
    fn sim_spot_values_analytic() {
        let rows = produce_cd2_sim_golden();
        let get = |id: &str| {
            rows.iter()
                .find(|r| r.id == id)
                .map(|r| r.canonical.as_str())
                .unwrap_or("")
        };
        assert!(get("d01-skeleton-roundtrip").contains("issues=0"));
        assert!(get("d02-skin-poses").contains("lbs=1.500,1.000,0.000"));
        assert!(get("d06-retarget-poses").contains("transferred=0.000,0.000,0.000,1.000"));
        assert!(get("d07-facial-fixture").contains("mouth_smile_l=0.800"));
        assert!(get("d16-cloth-scenes").contains("particles=36"));
        assert!(get("d17-effect-replay").contains("chunks=8"));
        assert!(get("d18-cache-replay").contains("verified=true"));
        assert!(get("d18-cache-replay").contains("resume_frame=2"));
        assert!(get("d20-preflight-report").contains("passed=false"));
        assert!(get("d20-preflight-report").contains("CHAR_UNWEIGHTED_VERTICES"));
    }
}
