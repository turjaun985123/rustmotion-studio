//! Phase F writer 2: domain C remaining dimensions, golden
//! producers executed in CI, and perf-sample judge inputs.
//!
//! Phase E counted C01..C20 x D01/D02/D03/D09/D10/D26 (120 cells)
//! and described D12/D27/D50 with zero counted. This module covers
//! the other 44 dimensions per workstream (the 41 never described
//! by Phase E plus D12/D27/D50) and claims, as code-exists
//! evidence only, the subset whose proof is executable here:
//! D11 determinism, D21 unit tests, D23 golden producers and
//! D25 CI gate for every C workstream, plus D13/D34/D35/D12 where
//! a concrete budget/fallback/tier/sample path exists. 0 cells are
//! closed by this pack: it is not wired into `lib.rs`, no test has
//! run, no perf sample has been measured. The integrator declares
//! the module; the existing CI core job (`cargo test --workspace
//! --locked`, ci.yml line 47) then executes every producer below
//! on each run, which is the D23/D25 design -- no workflow edit
//! is required for the golden leg.
//!
//! Golden data honesty: canonical strings are produced by calling
//! the real producer symbols on fixed seeded inputs and formatting
//! at fixed precision; spot values asserted in tests are analytic
//! (mip tables, draw counts, matrix elements), never copied from a
//! run this writer did not perform. The FNV hash of each canonical
//! string is the fixture identity the integrator records from the
//! first green CI run; inventing those hashes here would be
//! fabrication, so none is stated. Image/frame goldens for
//! C07/C12/C13/C14/C17/C18/C19/C20 remain awaiting human/hardware
//! verdicts -- only their table producers execute in CI.

use crate::evidence_cd_perf_golden::{
    judge_cd_perf, CdPerfEnvironment, CdPerfJudgement, CdPerfSamples, CD_PERF_CASES,
};

/// State of one remaining-dimension cell in this pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cd2State {
    /// Proof is executable in this pack; claimable by the
    /// integrator only after wiring + green CI on the exact commit.
    ClaimAfterCi,
    /// Real code/surface exists but the dimension's required proof
    /// (00-dimensions.md) is not met per workstream. Not claimed.
    Partial,
    /// Needs a human decision or real hardware. Not claimed.
    BlockedHuman,
    /// Already counted in an earlier phase. Never re-claimed.
    AlreadyCountedPrior,
}

/// Dimensions Phase E described but counted zero, plus every
/// dimension it never described: 44 of 50. D01/D02/D03/D09/D10/
/// D26 are excluded (counted in Phase E for domain C).
pub const CD2_REMAINING_DIMS: [u32; 44] = [
    4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
];

/// Dimensions counted for domain C in Phase E (excluded above).
pub const CD2_PHASE_E_COUNTED: [u32; 6] = [1, 2, 3, 9, 10, 26];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cd2Ws {
    pub ws: &'static str,
    pub title: &'static str,
    pub cell_base: u32,
    /// Concrete code this workstream's remaining-dimension rows
    /// point at (path + symbol, both real in the tree).
    pub ref_path: &'static str,
    pub ref_symbol: &'static str,
    /// Golden producer id (Phase E spec id, now executable).
    pub golden_id: &'static str,
    /// True when the image/frame part of D23 still awaits a
    /// human/hardware verdict; only the table producer runs in CI.
    pub golden_table_only: bool,
}

pub const CD2_RENDER_WS: &[Cd2Ws] = &[
    Cd2Ws {
        ws: "C01",
        title: "Scene graph",
        cell_base: 4001,
        ref_path: "crates/rm-core/src/render_pack_scene.rs",
        ref_symbol: "diff_hierarchies",
        golden_id: "c01-scene-conformance",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C02",
        title: "Transform hierarchy",
        cell_base: 4051,
        ref_path: "crates/rm-core/src/render_pack_scene.rs",
        ref_symbol: "Hierarchy::world_matrices",
        golden_id: "c02-transform-math",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C03",
        title: "Geometry and mesh",
        cell_base: 4101,
        ref_path: "crates/rm-render/src/pack_geometry.rs",
        ref_symbol: "unit_cube",
        golden_id: "c03-mesh-golden",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C04",
        title: "Materials and PBR",
        cell_base: 4151,
        ref_path: "crates/rm-core/src/render_pack_material.rs",
        ref_symbol: "eval_brdf",
        golden_id: "c04-material-matrix",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C05",
        title: "Textures and samplers",
        cell_base: 4201,
        ref_path: "crates/rm-core/src/render_pack_material.rs",
        ref_symbol: "mip_chain",
        golden_id: "c05-texture-fixtures",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C06",
        title: "Lighting",
        cell_base: 4251,
        ref_path: "crates/rm-core/src/render_pack_lighting.rs",
        ref_symbol: "distance_attenuation",
        golden_id: "c06-lighting-scenes",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C07",
        title: "Shadows",
        cell_base: 4301,
        ref_path: "crates/rm-core/src/render_pack_lighting.rs",
        ref_symbol: "cascade_splits",
        golden_id: "c07-shadow-golden",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C08",
        title: "Cameras",
        cell_base: 4351,
        ref_path: "crates/rm-core/src/render_pack_camera.rs",
        ref_symbol: "ProjectionPlan::matrix",
        golden_id: "c08-camera-conformance",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C09",
        title: "Culling and LOD",
        cell_base: 4401,
        ref_path: "crates/rm-render/src/perf_culling.rs",
        ref_symbol: "cull_items",
        golden_id: "c09-culling-bench",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C10",
        title: "Instancing and batching",
        cell_base: 4451,
        ref_path: "crates/rm-render/src/pack_instancing.rs",
        ref_symbol: "plan_instancing",
        golden_id: "c10-instancing-bench",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C11",
        title: "Render graph",
        cell_base: 4501,
        ref_path: "crates/rm-render/src/pack_graph.rs",
        ref_symbol: "RenderGraphPlan::compile",
        golden_id: "c11-graph-snapshots",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C12",
        title: "WebGPU backend",
        cell_base: 4551,
        ref_path: "crates/rm-render/src/pack_graph.rs",
        ref_symbol: "CapabilityPlan::downgrades",
        golden_id: "c12-webgpu-matrix",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C13",
        title: "WebGL2 fallback",
        cell_base: 4601,
        ref_path: "crates/rm-render/src/pack_graph.rs",
        ref_symbol: "CapabilityPlan::tier",
        golden_id: "c13-fallback-comparison",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C14",
        title: "Post-processing",
        cell_base: 4651,
        ref_path: "crates/rm-render/src/pack_post.rs",
        ref_symbol: "bloom_chain",
        golden_id: "c14-post-golden",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C15",
        title: "Color management",
        cell_base: 4701,
        ref_path: "crates/rm-core/src/render_pack_color.rs",
        ref_symbol: "rgb_srgb_to_linear",
        golden_id: "c15-color-roundtrip",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C16",
        title: "Particles and effects",
        cell_base: 4751,
        ref_path: "crates/rm-render/src/pack_post.rs",
        ref_symbol: "step_particles",
        golden_id: "c16-effect-scenes",
        golden_table_only: false,
    },
    Cd2Ws {
        ws: "C17",
        title: "Terrain and environment",
        cell_base: 4801,
        ref_path: "crates/rm-render/src/pack_post.rs",
        ref_symbol: "height_fog_factor",
        golden_id: "c17-environment-scene",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C18",
        title: "Text and 2D overlays",
        cell_base: 4851,
        ref_path: "crates/rm-render/src/pack_instancing.rs",
        ref_symbol: "pack_glyph_atlas",
        golden_id: "c18-text-golden",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C19",
        title: "Performance and GPU memory",
        cell_base: 4901,
        ref_path: "crates/rm-render/src/perf_bench.rs",
        ref_symbol: "standard_suite",
        golden_id: "c19-perf-dashboard",
        golden_table_only: true,
    },
    Cd2Ws {
        ws: "C20",
        title: "Renderer verification",
        cell_base: 4951,
        ref_path: "crates/rm-render/src/host_timestamp.rs",
        ref_symbol: "timing_report_lines",
        golden_id: "c20-compat-matrix",
        golden_table_only: true,
    },
];

/// Dimensions claimed (after CI) for one C workstream. Base
/// D11/D21/D23/D25 is the executable producer + its unit tests +
/// the existing workspace CI gate. Extras name their concrete
/// path in `dim_state`'s companion docs (f-cd-evidence.md).
pub fn cd2_render_claim_dims(ws: &str) -> Vec<u32> {
    let mut dims = vec![11, 21, 23, 25];
    match ws {
        // D13 memory: mip byte table / cull bounds / batch counts /
        // transient aliasing bytes / frame-cost budget.
        "C05" | "C09" | "C10" | "C11" | "C19" => dims.push(13),
        _ => {}
    }
    match ws {
        // D34 low-resource fallback: named downgrades / tier plan /
        // low-resource bench case.
        "C12" | "C13" | "C19" => dims.push(34),
        _ => {}
    }
    match ws {
        // D35 quality tiers: bloom chain levels / frame-cost tiers.
        "C14" | "C19" => dims.push(35),
        _ => {}
    }
    match ws {
        // D12 performance: non-hardware perf-loop cases judged from
        // measured CI samples (see bench judge inputs below).
        // C19/C20 stay BlockedHuman (hardware-gated).
        "C09" | "C10" => dims.push(12),
        _ => {}
    }
    dims.sort_unstable();
    dims
}

pub fn cd2_render_dim_state(ws: &str, dim: u32) -> Cd2State {
    if CD2_PHASE_E_COUNTED.contains(&dim) {
        return Cd2State::AlreadyCountedPrior;
    }
    if cd2_render_claim_dims(ws).contains(&dim) {
        return Cd2State::ClaimAfterCi;
    }
    if dim == 50 || (dim == 12 && matches!(ws, "C19" | "C20")) {
        return Cd2State::BlockedHuman;
    }
    Cd2State::Partial
}

/// Total C cells claimed after CI: 20*4 base + 5 D13 + 3 D34 +
/// 2 D35 + 2 D12 = 92. Of these, 8 D23 cells are table-only
/// (golden_table_only) and the integrator may exclude them,
/// giving an honest range of 84..=92 for domain C.
pub fn cd2_render_claim_total() -> usize {
    CD2_RENDER_WS
        .iter()
        .map(|w| cd2_render_claim_dims(w.ws).len())
        .sum()
}

pub fn validate_cd2_render() -> Vec<String> {
    let mut problems = Vec::new();
    if CD2_RENDER_WS.len() != 20 {
        problems.push(format!(
            "expected 20 workstreams, got {}",
            CD2_RENDER_WS.len()
        ));
    }
    if CD2_REMAINING_DIMS.len() + CD2_PHASE_E_COUNTED.len() != 50 {
        problems.push("remaining + phase-E dims must cover 50".to_string());
    }
    for (i, w) in CD2_RENDER_WS.iter().enumerate() {
        if w.cell_base != 4001 + (i as u32) * 50 {
            problems.push(format!("{} bad cell_base {}", w.ws, w.cell_base));
        }
        if !w.ref_path.starts_with("crates/") || !w.ref_path.ends_with(".rs") {
            problems.push(format!("{} bad ref_path", w.ws));
        }
        for dim in cd2_render_claim_dims(w.ws) {
            if !CD2_REMAINING_DIMS.contains(&dim) {
                problems.push(format!("{} claims non-remaining D{dim}", w.ws));
            }
        }
        if CD2_RENDER_WS[..i]
            .iter()
            .any(|p| p.golden_id == w.golden_id)
        {
            problems.push(format!("{} duplicate golden id", w.ws));
        }
    }
    if cd2_render_claim_total() != 92 {
        problems.push(format!("claim total {} != 92", cd2_render_claim_total()));
    }
    problems
}

// ---- Golden producers (executed by CI unit tests once wired) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd2GoldenRow {
    pub ws: &'static str,
    pub id: &'static str,
    /// Canonical producer output at fixed precision. This string
    /// is the golden fixture data; `hash` is its identity.
    pub canonical: String,
    pub hash: u64,
}

pub fn cd2_fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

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

/// Run all 20 C golden producers on fixed inputs. Pure and
/// deterministic: same output on every machine, no clock, no I/O.
pub fn produce_cd2_render_golden() -> Vec<Cd2GoldenRow> {
    use rm_core::render_pack_camera::ProjectionPlan;
    use rm_core::render_pack_color::{rgb_linear_to_srgb, rgb_srgb_to_linear};
    use rm_core::render_pack_lighting::{cascade_splits, distance_attenuation};
    use rm_core::render_pack_material::{eval_brdf, mip_chain, PbrParams};
    use rm_core::render_pack_scene::{diff_hierarchies, Hierarchy, SceneNodePlan, Trs};

    let mut out = Vec::with_capacity(20);

    // C01: hierarchy diff (renamed child, added leaf).
    let node = |id: u64, parent: Option<u64>, name: &str| SceneNodePlan::new(id, parent, name);
    let before = Hierarchy::build(vec![node(1, None, "root"), node(2, Some(1), "arm")])
        .expect("fixture hierarchy");
    let after = Hierarchy::build(vec![
        node(1, None, "root"),
        node(2, Some(1), "arm_l"),
        node(3, Some(2), "hand"),
    ])
    .expect("fixture hierarchy");
    let diff = diff_hierarchies(&before, &after);
    out.push(row(
        "C01",
        "c01-scene-conformance",
        format!(
            "len={} preorder={:?} added={:?} removed={:?} moved={:?} renamed={:?} hash={:016x}",
            after.len(),
            after.preorder(),
            diff.added,
            diff.removed,
            diff.moved,
            diff.renamed,
            after.content_hash()
        ),
    ));

    // C02: world matrix translation composes parent + child.
    let mut parent = node(1, None, "root");
    parent.local = Trs {
        translation: [10.0, 0.0, 0.0],
        ..Trs::default()
    };
    let mut child = node(2, Some(1), "child");
    child.local = Trs {
        translation: [1.0, 2.0, 3.0],
        ..Trs::default()
    };
    let hierarchy = Hierarchy::build(vec![parent, child]).expect("fixture hierarchy");
    let world = hierarchy.world_matrices();
    let m = world[&2];
    out.push(row(
        "C02",
        "c02-transform-math",
        format!(
            "world_t={},{},{} diag={},{},{}",
            f3(m[12]),
            f3(m[13]),
            f3(m[14]),
            f3(m[0]),
            f3(m[5]),
            f3(m[10])
        ),
    ));

    // C03: unit cube geometry.
    let cube = crate::pack_geometry::unit_cube();
    let (lo, hi) = cube.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
    out.push(row(
        "C03",
        "c03-mesh-golden",
        format!(
            "tris={} issues={} bounds={}..{} area={}",
            cube.triangle_count(),
            cube.validate().len(),
            v3(lo),
            v3(hi),
            f3(cube.surface_area())
        ),
    ));

    // C04: BRDF samples, dielectric vs metal at normal incidence.
    let dielectric = eval_brdf(
        &PbrParams::default(),
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    );
    let metal = eval_brdf(
        &PbrParams {
            metallic: 1.0,
            roughness: 0.25,
            ..PbrParams::default()
        },
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    );
    out.push(row(
        "C04",
        "c04-material-matrix",
        format!("dielectric={} metal={}", v3(dielectric), v3(metal)),
    ));

    // C05: mip chain table (exact).
    let chain = mip_chain(256, 128);
    let pixels: u64 = chain.iter().map(|(w, h)| *w as u64 * *h as u64).sum();
    let sizes: Vec<String> = chain.iter().map(|(w, h)| format!("{w}x{h}")).collect();
    out.push(row(
        "C05",
        "c05-texture-fixtures",
        format!(
            "levels={} sizes={} pixels={pixels}",
            chain.len(),
            sizes.join(",")
        ),
    ));

    // C06: attenuation samples.
    let att: Vec<String> = [1.0f32, 2.0, 4.0, 8.0]
        .iter()
        .map(|d| f3(distance_attenuation(*d, 16.0)))
        .collect();
    out.push(row(
        "C06",
        "c06-lighting-scenes",
        format!("attenuation@1,2,4,8={}", att.join(",")),
    ));

    // C07: cascade splits table (image golden awaiting verdict).
    let splits: Vec<String> = cascade_splits(0.1, 100.0, 4, 0.5)
        .iter()
        .map(|s| f3(*s))
        .collect();
    out.push(row(
        "C07",
        "c07-shadow-golden",
        format!("splits={}", splits.join(",")),
    ));

    // C08: projection matrix elements.
    let proj = ProjectionPlan::Perspective {
        fov_y_deg: 60.0,
        aspect: 16.0 / 9.0,
        near: 0.1,
        far: 100.0,
    };
    let pm = proj.matrix();
    out.push(row(
        "C08",
        "c08-camera-conformance",
        format!(
            "m0={} m5={} m10={} m14={}",
            f3(pm[0]),
            f3(pm[5]),
            f3(pm[10]),
            f3(pm[14])
        ),
    ));

    // C09: seeded cull scene -- visible, frustum, layer, distance.
    use crate::perf_culling::{cull_items, Aabb, CullItem, Frustum};
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let frustum = Frustum::from_view_projection(&identity);
    let item = |id: u32, centre: [f32; 3], max_distance: f32, layer_mask: u32| CullItem {
        id,
        aabb: Aabb::new(
            [centre[0] - 0.1, centre[1] - 0.1, centre[2] - 0.1],
            [centre[0] + 0.1, centre[1] + 0.1, centre[2] + 0.1],
        ),
        max_distance,
        layer_mask,
    };
    let items = vec![
        item(1, [0.0, 0.0, 0.5], f32::INFINITY, 1),
        item(2, [10.0, 0.0, 0.5], f32::INFINITY, 1),
        item(3, [0.0, 0.0, 0.5], f32::INFINITY, 2),
        item(4, [0.0, 0.0, 0.5], 0.1, 1),
    ];
    let report = cull_items(&items, &frustum, [0.0, 0.0, 0.0], 1);
    out.push(row(
        "C09",
        "c09-culling-bench",
        format!(
            "visible={:?} frustum_culled={} distance_culled={} layer_culled={}",
            report.visible, report.frustum_culled, report.distance_culled, report.layer_culled
        ),
    ));

    // C10: instancing plan (6 same mesh/material + transparent + unique).
    use crate::pack_instancing::{draw_call_savings, plan_instancing, DrawItemPlan};
    let draw = |entity: u64, mesh: u64, transparent: bool| DrawItemPlan {
        entity,
        mesh,
        material: 7,
        transparent,
        depth: entity as f32,
        triangle_count: 12,
        screen_area_px: 100.0,
    };
    let mut draws: Vec<DrawItemPlan> = (1..=6).map(|e| draw(e, 42, false)).collect();
    draws.push(draw(7, 42, true));
    draws.push(draw(8, 99, false));
    let (batches, individual) = plan_instancing(&draws, 2);
    let (before_calls, after_calls) = draw_call_savings(&draws, 2);
    out.push(row(
        "C10",
        "c10-instancing-bench",
        format!(
            "batches={batches:?} individual={individual:?} calls={before_calls}->{after_calls}"
        ),
    ));

    // C11: render-graph compile order + transient bytes.
    use crate::pack_graph::{PassPlan, RenderGraphPlan, ResourceKindPlan, ResourcePlan};
    let resource = |name: &str, kind: ResourceKindPlan, imported: bool| ResourcePlan {
        name: name.to_string(),
        kind,
        width: 640,
        height: 360,
        bytes_per_pixel: 4,
        imported,
    };
    let graph = RenderGraphPlan {
        resources: vec![
            resource("depth", ResourceKindPlan::DepthTarget, false),
            resource("color", ResourceKindPlan::ColorTarget, false),
            resource("swap", ResourceKindPlan::ColorTarget, true),
        ],
        passes: vec![
            PassPlan::new("shadow").writes("depth"),
            PassPlan::new("main").reads("depth").writes("color"),
            PassPlan::new("post").reads("color").writes("swap"),
        ],
    };
    let order = graph.compile().unwrap_or_default();
    out.push(row(
        "C11",
        "c11-graph-snapshots",
        format!(
            "order={} transient_bytes={}",
            order.join(">"),
            graph.transient_bytes_unaliased(&order)
        ),
    ));

    // C12/C13: capability tiers + named downgrades (table only;
    // browser frame goldens awaiting real-browser runs).
    use crate::pack_graph::CapabilityPlan;
    let full = CapabilityPlan {
        compute_shaders: true,
        storage_buffers: true,
        timestamp_queries: true,
        max_texture_size: 16384,
        max_color_attachments: 8,
        bc_compression: true,
        astc_compression: true,
    };
    out.push(row(
        "C12",
        "c12-webgpu-matrix",
        format!("tier={:?} downgrades={:?}", full.tier(), full.downgrades()),
    ));
    let fallback = CapabilityPlan::default();
    out.push(row(
        "C13",
        "c13-fallback-comparison",
        format!(
            "tier={:?} downgrades={} clamp={}",
            fallback.tier(),
            fallback.downgrades().join(","),
            fallback.clamp_texture_size(8192)
        ),
    ));

    // C14: bloom chain + kernel sum (scene golden awaiting verdict).
    let chain = crate::pack_post::bloom_chain(640, 360, 5, 8);
    let kernel_sum: f32 = crate::pack_post::gaussian_kernel(1.0).iter().sum();
    let sizes: Vec<String> = chain.iter().map(|(w, h)| format!("{w}x{h}")).collect();
    out.push(row(
        "C14",
        "c14-post-golden",
        format!("bloom={} kernel_sum={}", sizes.join(","), f3(kernel_sum)),
    ));

    // C15: sRGB round-trip table.
    let linear = rgb_srgb_to_linear([0.5, 0.25, 1.0]);
    let back = rgb_linear_to_srgb(linear);
    out.push(row(
        "C15",
        "c15-color-roundtrip",
        format!("linear={} roundtrip={}", v3(linear), v3(back)),
    ));

    // C16: seeded particles, fixed steps.
    let mut rng = crate::pack_post::SeededRng(42);
    let mut particles = crate::pack_post::spawn_cone(
        &mut rng,
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        25.0,
        (1.0, 2.0),
        (0.5, 1.5),
        16,
    );
    for _ in 0..10 {
        crate::pack_post::step_particles(
            &mut particles,
            1.0 / 60.0,
            [0.0, -9.8, 0.0],
            0.1,
            [0.0; 3],
            Some(0.0),
        );
    }
    let pos_sum: f32 = particles
        .iter()
        .map(|p| p.position[0] + p.position[1] + p.position[2])
        .sum();
    out.push(row(
        "C16",
        "c16-effect-scenes",
        format!("alive={} pos_sum={}", particles.len(), f3(pos_sum)),
    ));

    // C17: fog + sky samples (scene golden awaiting verdict).
    let fog = crate::pack_post::height_fog_factor(2.0, 0.0, 50.0, 0.02, 0.1);
    let sky =
        crate::pack_post::sky_gradient(1.0, [0.8, 0.85, 0.9], [0.2, 0.4, 0.8], [0.3, 0.25, 0.2]);
    out.push(row(
        "C17",
        "c17-environment-scene",
        format!("fog={} sky_zenith={}", f3(fog), v3(sky)),
    ));

    // C18: glyph atlas packing (Bangla frame awaiting shaping proof).
    use crate::pack_instancing::{pack_glyph_atlas, GlyphRectPlan};
    let glyphs: Vec<GlyphRectPlan> = (0..12u32)
        .map(|id| GlyphRectPlan {
            id,
            width: 16 + (id % 3) * 8,
            height: 24,
        })
        .collect();
    let (placements, pages) = pack_glyph_atlas(&glyphs, 128, 2);
    let placed: Vec<String> = placements
        .iter()
        .map(|p| format!("{}@{},{},p{}", p.id, p.x, p.y, p.page))
        .collect();
    out.push(row(
        "C18",
        "c18-text-golden",
        format!("pages={pages} placements={}", placed.join(";")),
    ));

    // C19: bench suite ids + frame-cost violations (dashboard and
    // measured numbers awaiting hardware; counts are exact).
    let suite = crate::perf_bench::standard_suite();
    let ids: Vec<&str> = suite.iter().map(|s| s.id.as_str()).collect();
    let cost = crate::pack_instancing::FrameCostPlan {
        draw_calls: 500,
        triangles: 2_000_000,
        overdraw: 3.5,
        texture_bytes: 0,
        shadow_map_bytes: 0,
    };
    out.push(row(
        "C19",
        "c19-perf-dashboard",
        format!(
            "suite={} violations={}",
            ids.join(","),
            cost.budget_violations(100, 1_000_000, 2.0).len()
        ),
    ));

    // C20: debug views + labelled timing lines (matrix cells
    // awaiting real backend runs).
    let views: Vec<&str> = crate::pack_graph::DebugViewPlan::all()
        .iter()
        .map(|v| v.as_str())
        .collect();
    let lines = crate::host_timestamp::timing_report_lines(&[], true);
    out.push(row(
        "C20",
        "c20-compat-matrix",
        format!("views={} timing_lines={}", views.join(","), lines.join("|")),
    ));

    out
}

/// CI design for the golden leg (integrator executes; this writer
/// edits no workflow file).
pub const CD2_CI_GOLDEN_STEPS: &[&str] = &[
    "declare evidence2_cd_render + evidence2_cd_sim in rm-render lib.rs and evidence2_cd_rig in rm-animation lib.rs",
    "existing CI core job cargo test --workspace --locked executes all 40 producers (20 C + 11 D character/sim + 9 D animation)",
    "record each Cd2GoldenRow hash from the first green run into the Phase F ledger entry; a later hash change fails the determinism/spot tests or needs the proof_golden update discipline (inspection + reason + same commit)",
    "never commit PNG fixtures; canonical strings/hashes only (tests/golden/stats.json discipline)",
];

// ---- Perf-sample judge inputs ----

/// One bench-sample judge input, mirroring the JSON shape
/// `rustmotion host bench-judge` already consumes (case_id,
/// adapter, device_type, os, cpu, driver, git_commit, frame_ms,
/// frame_hashes) plus warmup/rss/sample_kind. Samples are always
/// caller-measured; this module measures nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct Cd2BenchInput {
    pub case_id: &'static str,
    pub adapter: String,
    pub device_type: String,
    pub os: String,
    pub cpu: String,
    pub driver: String,
    pub git_commit: String,
    pub warmup: usize,
    /// Per-frame times in ms. Aggregates are rejected: the judge
    /// needs the distribution, not a wall-time average.
    pub frame_ms: Vec<f64>,
    pub peak_rss_mib: u64,
    pub frame_hashes: Vec<String>,
    /// Must be "per-frame"; anything else is invalid input.
    pub sample_kind: &'static str,
}

pub fn cd2_classify_environment(adapter: &str, device_type: &str) -> CdPerfEnvironment {
    let haystack = format!(
        "{} {}",
        adapter.to_ascii_lowercase(),
        device_type.to_ascii_lowercase()
    );
    if ["llvmpipe", "lavapipe", "swiftshader", "software", "cpu"]
        .iter()
        .any(|marker| haystack.contains(marker))
    {
        return CdPerfEnvironment::Software;
    }
    if adapter.trim().is_empty() {
        return CdPerfEnvironment::Unknown;
    }
    CdPerfEnvironment::Hardware
}

/// Validate judge input shape before judging. Empty = judgeable.
pub fn validate_cd2_bench_input(input: &Cd2BenchInput) -> Vec<String> {
    let mut problems = Vec::new();
    if !CD_PERF_CASES.iter().any(|c| c.id == input.case_id) {
        problems.push(format!("unknown perf case {}", input.case_id));
    }
    if input.sample_kind != "per-frame" {
        problems.push(format!(
            "sample_kind {} is not per-frame",
            input.sample_kind
        ));
    }
    for (field, value) in [
        ("adapter", &input.adapter),
        ("os", &input.os),
        ("cpu", &input.cpu),
        ("driver", &input.driver),
        ("git_commit", &input.git_commit),
    ] {
        if value.trim().is_empty() {
            problems.push(format!("empty {field}"));
        }
    }
    if input.warmup >= input.frame_ms.len() && !input.frame_ms.is_empty() {
        problems.push("warmup consumes all samples".to_string());
    }
    if input.frame_ms.iter().any(|t| !t.is_finite() || *t < 0.0) {
        problems.push("non-finite or negative frame time".to_string());
    }
    if !input.frame_hashes.is_empty() && input.frame_hashes.len() != input.frame_ms.len() {
        problems.push("frame_hashes must be empty or one per frame".to_string());
    }
    problems
}

/// Judge one measured input against its Phase E perf case.
/// Returns validation problems instead of a judgement when the
/// input shape is wrong -- an aggregate can never pass by accident.
pub fn judge_cd2_bench_input(input: &Cd2BenchInput) -> Result<CdPerfJudgement, Vec<String>> {
    let problems = validate_cd2_bench_input(input);
    if !problems.is_empty() {
        return Err(problems);
    }
    let case = CD_PERF_CASES
        .iter()
        .find(|c| c.id == input.case_id)
        .expect("validated case id");
    let hash_stable = !input.frame_hashes.is_empty()
        && input
            .frame_hashes
            .iter()
            .all(|h| h == &input.frame_hashes[0]);
    Ok(judge_cd_perf(
        case,
        &CdPerfSamples {
            environment: cd2_classify_environment(&input.adapter, &input.device_type),
            times_ms: input.frame_ms.clone(),
            warmup: input.warmup,
            rss_mib: input.peak_rss_mib,
            hash_stable,
        },
    ))
}

/// Synthetic judge test vectors. These are NOT measurements and
/// must never be reported as performance numbers; they exist so CI
/// proves every judge verdict path before real samples arrive.
pub fn cd2_synthetic_judge_vectors() -> Vec<(&'static str, Cd2BenchInput)> {
    let base = |case_id: &'static str, adapter: &str, ms: f64, n: usize| Cd2BenchInput {
        case_id,
        adapter: adapter.to_string(),
        device_type: "Cpu".to_string(),
        os: "linux".to_string(),
        cpu: "synthetic-vector".to_string(),
        driver: "synthetic".to_string(),
        git_commit: "synthetic-not-a-measurement".to_string(),
        warmup: 5,
        frame_ms: vec![ms; n],
        peak_rss_mib: 512,
        frame_hashes: vec!["synthetic".to_string(); n],
        sample_kind: "per-frame",
    };
    vec![
        (
            "c09-software-pass",
            base("c09-culling-large-scene", "llvmpipe", 4.0, 60),
        ),
        (
            "c10-software-over-budget",
            base("c10-instancing-draws", "llvmpipe", 99.0, 60),
        ),
        (
            "c19-software-undecidable",
            base("c19-frame-budget", "llvmpipe", 4.0, 60),
        ),
        (
            "c19-no-samples-awaiting",
            base("c19-frame-budget", "llvmpipe", 4.0, 0),
        ),
        (
            "d15-insufficient",
            base("d15-physics-step", "llvmpipe", 1.0, 10),
        ),
    ]
}

/// CI design for the perf leg (integrator executes).
pub const CD2_CI_PERF_STEPS: &[&str] = &[
    "CI feeds measured per-frame samples (host_perf_hooks FrameHooks / host_render_hooks phases around the renderer bench and fox-dialogue render) into Cd2BenchInput; wall-time aggregates are rejected by validate_cd2_bench_input",
    "software adapter (llvmpipe) samples gate RSS/hash/p95 only for non-hardware cases C09/C10/D14/D15/D16/D18 and are labelled not GPU performance",
    "C19/C20 hardware cases stay UndecidableSoftware/AwaitingHardware in CI until the user runs the same input shape on the Vega 7 PC",
    "report lines carry adapter, driver, git_commit and environment label; no baseline is admitted from software evidence (host_bench RM-1850 law)",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence_cd_perf_golden::CdPerfVerdict;

    #[test]
    fn remaining_table_valid_and_claims_92() {
        assert_eq!(validate_cd2_render(), Vec::<String>::new());
        assert_eq!(cd2_render_claim_total(), 92);
        assert_eq!(
            CD2_RENDER_WS.iter().filter(|w| w.golden_table_only).count(),
            8
        );
        // No double claim against Phase E counted dims.
        for w in CD2_RENDER_WS {
            for dim in cd2_render_claim_dims(w.ws) {
                assert!(!CD2_PHASE_E_COUNTED.contains(&dim), "{} D{dim}", w.ws);
            }
        }
        assert_eq!(cd2_render_dim_state("C19", 12), Cd2State::BlockedHuman);
        assert_eq!(cd2_render_dim_state("C01", 50), Cd2State::BlockedHuman);
        assert_eq!(cd2_render_dim_state("C01", 4), Cd2State::Partial);
    }

    #[test]
    fn golden_producers_deterministic_20_rows() {
        let first = produce_cd2_render_golden();
        let second = produce_cd2_render_golden();
        assert_eq!(first, second);
        assert_eq!(first.len(), 20);
        for (row, ws) in first.iter().zip(CD2_RENDER_WS.iter()) {
            assert_eq!(row.ws, ws.ws);
            assert_eq!(row.id, ws.golden_id);
            assert!(!row.canonical.is_empty(), "{}", row.id);
            assert_eq!(row.hash, cd2_fnv(&row.canonical));
        }
    }

    #[test]
    fn golden_spot_values_analytic() {
        let rows = produce_cd2_render_golden();
        let get = |id: &str| {
            rows.iter()
                .find(|r| r.id == id)
                .map(|r| r.canonical.as_str())
                .unwrap_or("")
        };
        assert!(get("c01-scene-conformance").contains("renamed=[2]"));
        assert!(get("c02-transform-math").contains("world_t=11.000,2.000,3.000"));
        assert!(get("c03-mesh-golden").contains("tris=12"));
        assert!(get("c05-texture-fixtures").contains("levels=9"));
        assert!(get("c05-texture-fixtures").contains("256x128"));
        assert!(get("c08-camera-conformance").contains("m5=1.732"));
        assert!(get("c09-culling-bench").contains("visible=[1]"));
        assert!(get("c10-instancing-bench").contains("calls=8->3"));
        assert!(get("c11-graph-snapshots").contains("main"));
        assert!(get("c12-webgpu-matrix").contains("NativeFull"));
        assert!(get("c13-fallback-comparison").contains("WebGl2Fallback"));
        assert!(get("c14-post-golden").contains("bloom=320x180"));
        assert!(get("c15-color-roundtrip").contains("linear=0.214"));
        assert!(get("c20-compat-matrix").contains("views="));
    }

    #[test]
    fn bench_judge_vectors_cover_verdicts() {
        let verdicts: Vec<CdPerfVerdict> = cd2_synthetic_judge_vectors()
            .iter()
            .map(|(_, input)| {
                judge_cd2_bench_input(input)
                    .expect("synthetic vector shape")
                    .verdict
            })
            .collect();
        assert_eq!(
            verdicts,
            vec![
                CdPerfVerdict::Pass,
                CdPerfVerdict::Fail,
                CdPerfVerdict::UndecidableSoftware,
                CdPerfVerdict::AwaitingHardware,
                CdPerfVerdict::InsufficientSamples,
            ]
        );
    }

    #[test]
    fn bench_input_rejects_aggregates_and_bad_shape() {
        let mut input = cd2_synthetic_judge_vectors()[0].1.clone();
        input.sample_kind = "aggregate-wall-time";
        assert!(judge_cd2_bench_input(&input).is_err());
        let mut input = cd2_synthetic_judge_vectors()[0].1.clone();
        input.git_commit = String::new();
        assert!(validate_cd2_bench_input(&input)
            .iter()
            .any(|p| p.contains("git_commit")));
        let mut input = cd2_synthetic_judge_vectors()[0].1.clone();
        input.frame_hashes.pop();
        assert!(judge_cd2_bench_input(&input).is_err());
    }
}
