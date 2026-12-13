//! Phase E writer 2: per-workstream evidence, domain C
//! (3D engine & rendering, C01..C20, RM-4001..RM-5000).
//!
//! Concrete evidence records for dimensions D01 outcome, D02
//! model, D03 identity, D09 validation, D10 errors, D12 cost
//! model (labelled, never measured), D26 docs, D27 tutorial and
//! D50 ownership/runbook, each referencing real code already in
//! the tree. Golden producers are specs as data only.
//!
//! Honesty: code-exists evidence, 0 cells closed. This module is
//! not wired into `lib.rs` by this slice (new-files-only law);
//! the integrator declares it and CI judges it. No GPU/browser
//! number is claimed; look/hardware verdicts stay with the
//! user's Vega 7 PC and real browsers.

/// One error-taxonomy entry (dimension D10). Codes that exist in
/// `docs/ERROR_CODES.md` / module issue enums are referenced as-is;
/// any other code is a *proposed* subcode for integrator
/// registration, never claimed as already registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdErrorSpec {
    pub code: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

/// Performance budget (dimension D12). The only kind this pack may
/// carry is a labelled cost model: no measured frame/GPU number is
/// stated anywhere in these records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdCostKind {
    ModelNotMeasured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdCostModel {
    pub kind: CdCostKind,
    pub unit: &'static str,
    pub formula: &'static str,
    pub target: &'static str,
}

/// Golden-producer specification as data (feeds dimension D23 at
/// integration; this pack produces no fixture and claims none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdGoldenState {
    /// Spec only: producer not run for this workstream yet.
    SpecOnly,
    /// Image/look judgement owed by a human or real hardware.
    AwaitingVerdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdGoldenProducer {
    pub id: &'static str,
    pub producer_path: &'static str,
    pub producer_symbol: &'static str,
    pub fixture: &'static str,
    pub tolerance: &'static str,
    pub state: CdGoldenState,
}

/// Per-workstream evidence record for dimensions
/// D01/D02/D03/D09/D10/D12/D26/D27/D50. `owner_person` is `None`
/// by construction: naming owners is a human decision (D50 is
/// therefore partial, never closed by this pack).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdEvidence {
    pub ws: &'static str,
    pub title: &'static str,
    /// First RM cell of the workstream range.
    pub cell_base: u32,
    /// D01 outcome (one paragraph in docs/mega/e-cd-evidence.md).
    pub outcome: &'static str,
    pub non_goals: &'static str,
    pub target_user: &'static str,
    /// D02 model/schema: real code path + symbol.
    pub model_path: &'static str,
    pub model_symbol: &'static str,
    /// D03 stable identity/reference rule.
    pub identity_rule: &'static str,
    /// D09 validation/preflight: real code path + symbol + check.
    pub validation_path: &'static str,
    pub validation_symbol: &'static str,
    pub validation_check: &'static str,
    /// D10 error taxonomy (at least two entries).
    pub errors: &'static [CdErrorSpec],
    /// D12 labelled cost model.
    pub cost: CdCostModel,
    /// D26 documentation reference (existing doc).
    pub docs_ref: &'static str,
    /// D27 tutorial: runnable steps against the real symbols.
    pub tutorial_steps: &'static [&'static str],
    /// D50 ownership/runbook (role only; person unnamed).
    pub owner_role: &'static str,
    pub owner_person: Option<&'static str>,
    pub runbook_steps: &'static [&'static str],
    pub golden: CdGoldenProducer,
}

/// Dimensions this pack evidences per workstream, in order.
pub const CD_CLAIMED_DIMENSIONS: [u32; 9] = [1, 2, 3, 9, 10, 12, 26, 27, 50];

impl CdEvidence {
    /// RM cell number for a 1-based dimension in this workstream.
    pub fn cell(&self, dimension: u32) -> u32 {
        self.cell_base + dimension - 1
    }

    /// The nine claimed cells (code-exists evidence, 0 closed).
    pub fn claimed_cells(&self) -> [u32; 9] {
        let mut out = [0u32; 9];
        let mut i = 0;
        while i < CD_CLAIMED_DIMENSIONS.len() {
            out[i] = self.cell(CD_CLAIMED_DIMENSIONS[i]);
            i += 1;
        }
        out
    }
}

/// Structural validation of an evidence table. Returns one string
/// per problem; empty means the table is internally honest
/// (complete fields, sequential cell bases, labelled cost models,
/// unnamed owners, spec-only goldens).
pub fn validate_cd_evidence(records: &[CdEvidence], first_base: u32) -> Vec<String> {
    let mut problems = Vec::new();
    if records.len() != 20 {
        problems.push(format!("expected 20 workstreams, got {}", records.len()));
    }
    for (i, r) in records.iter().enumerate() {
        let want_base = first_base + (i as u32) * 50;
        if r.cell_base != want_base {
            problems.push(format!(
                "{} cell_base {} != {}",
                r.ws, r.cell_base, want_base
            ));
        }
        for (field, value) in [
            ("title", r.title),
            ("outcome", r.outcome),
            ("non_goals", r.non_goals),
            ("target_user", r.target_user),
            ("identity_rule", r.identity_rule),
            ("validation_check", r.validation_check),
            ("docs_ref", r.docs_ref),
            ("owner_role", r.owner_role),
        ] {
            if value.trim().is_empty() {
                problems.push(format!("{} empty {}", r.ws, field));
            }
        }
        for path in [r.model_path, r.validation_path, r.golden.producer_path] {
            if !path.starts_with("crates/") || !path.ends_with(".rs") {
                problems.push(format!("{} bad code path {}", r.ws, path));
            }
        }
        if !r.docs_ref.starts_with("docs/") {
            problems.push(format!("{} docs_ref not under docs/", r.ws));
        }
        if r.errors.len() < 2 {
            problems.push(format!("{} needs >=2 error specs", r.ws));
        }
        for e in r.errors {
            if e.code.is_empty() || e.hint.trim().is_empty() {
                problems.push(format!("{} error spec incomplete", r.ws));
            }
        }
        if r.cost.kind != CdCostKind::ModelNotMeasured {
            problems.push(format!("{} cost model not labelled", r.ws));
        }
        if r.tutorial_steps.len() < 3 || r.runbook_steps.len() < 3 {
            problems.push(format!("{} tutorial/runbook too short", r.ws));
        }
        if r.owner_person.is_some() {
            problems.push(format!("{} owner person invented", r.ws));
        }
        if r.golden.id.is_empty() || r.golden.tolerance.trim().is_empty() {
            problems.push(format!("{} golden spec incomplete", r.ws));
        }
        if records[..i]
            .iter()
            .any(|p| p.ws == r.ws || p.golden.id == r.golden.id)
        {
            problems.push(format!("{} duplicate ws/golden id", r.ws));
        }
    }
    problems
}

pub const CD_RENDER_EVIDENCE: &[CdEvidence] = &[
    CdEvidence {
        ws: "C01",
        title: "Scene graph",
        cell_base: 4001,
        outcome: "Stable production hierarchy with groups, prefabs and references an editor/agent can trust.",
        non_goals: "Not a general ECS or scripting runtime.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_scene.rs",
        model_symbol: "Hierarchy",
        identity_rule: "Node ids unique per hierarchy; prefab overrides keyed by node id, never by name or index.",
        validation_path: "crates/rm-core/src/render_pack_scene.rs",
        validation_symbol: "Hierarchy::build",
        validation_check: "cycle, depth>MAX_DEPTH and duplicate-id rejection",
        errors: &[
            CdErrorSpec {
                code: "project_error",
                hint: "fix the named node id/parent and re-validate",
                retryable: false,
            },
            CdErrorSpec {
                code: "not_found",
                hint: "relink the prefab reference or remove the override",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "nodes",
            formula: "O(n) build + O(n) world-matrix pass",
            target: "cost model only: 10k nodes validated in one pass, no ms claimed",
        },
        docs_ref: "docs/WORLD_MODEL.md",
        tutorial_steps: &[
            "Build a 3-node Hierarchy with Hierarchy::build",
            "Add a prefab override and resolve_prefab_overrides",
            "Diff two hierarchies with diff_hierarchies and read the semantic diff",
        ],
        owner_role: "render/scene owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Reproduce with the conformance fixture hierarchy",
            "Check SceneError variant before touching evaluator wiring",
            "Escalate prefab loss reports to session/editor owners",
        ],
        golden: CdGoldenProducer {
            id: "c01-scene-conformance",
            producer_path: "crates/rm-core/src/render_pack_scene.rs",
            producer_symbol: "diff_hierarchies",
            fixture: "group+prefab hierarchy hash/diff",
            tolerance: "exact hash; diff entries exact",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C02",
        title: "Transform hierarchy",
        cell_base: 4051,
        outcome: "Exact local/world transforms with pivots, parenting and cycle safety.",
        non_goals: "Not physics transform sync or constraint solving (D05).",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_scene.rs",
        model_symbol: "Trs::to_matrix",
        identity_rule: "Transform identity is the node id; pivot is data on Trs, not a hidden parent node.",
        validation_path: "crates/rm-core/src/render_pack_scene.rs",
        validation_symbol: "world_matrices",
        validation_check: "finite TRS, unit rotation, depth bound",
        errors: &[
            CdErrorSpec {
                code: "project_error",
                hint: "replace non-finite/zero-scale TRS values",
                retryable: false,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "parent must exist and not create a cycle",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "nodes",
            formula: "O(n) matrix compose, 4x4 multiply per node",
            target: "cost model only: linear in depth-bounded nodes",
        },
        docs_ref: "docs/WORLD_MODEL.md",
        tutorial_steps: &[
            "Compose Trs::to_matrix with a pivot offset",
            "Compute world_matrices for a 3-deep chain",
            "Verify mat_det3 sign after a mirrored parent",
        ],
        owner_role: "render/scene owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Compare against transform math fixture before blaming renderer",
            "Check non-uniform-scale normal path separately",
            "Escalate cycle reports with the node-id chain",
        ],
        golden: CdGoldenProducer {
            id: "c02-transform-math",
            producer_path: "crates/rm-core/src/render_pack_scene.rs",
            producer_symbol: "world_matrices",
            fixture: "pivot+mirror chain matrices",
            tolerance: "1e-6 per element",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C03",
        title: "Geometry and mesh",
        cell_base: 4101,
        outcome: "Meshes, primitives, bounds and tangents that support real imported content.",
        non_goals: "Not DCC modelling tools or sculpting.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_geometry.rs",
        model_symbol: "MeshPlan",
        identity_rule: "Mesh identity is content hash of positions+indices; LODs reference the source mesh id.",
        validation_path: "crates/rm-render/src/pack_geometry.rs",
        validation_symbol: "MeshPlan::validate",
        validation_check: "degenerate triangles, index range, finite positions",
        errors: &[
            CdErrorSpec {
                code: "asset_error",
                hint: "re-export the mesh; degenerate triangles are listed",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "index buffer references a missing vertex",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "triangles",
            formula: "O(t) validate/bounds, O(v) normals",
            target: "cost model only: budget counted in triangles, not ms",
        },
        docs_ref: "docs/ASSETS.md",
        tutorial_steps: &[
            "Validate a cube MeshPlan and read bounds",
            "Compute area-weighted normals and UV tangents",
            "Weld vertices and compare triangle_count",
        ],
        owner_role: "render/geometry owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Reproduce with the failing imported mesh fixture",
            "Separate import loss from validation rejection",
            "Escalate skinned/morph gaps to D02 owner",
        ],
        golden: CdGoldenProducer {
            id: "c03-mesh-golden",
            producer_path: "crates/rm-render/src/pack_geometry.rs",
            producer_symbol: "MeshPlan::validate",
            fixture: "cube/sphere bounds+normal hash",
            tolerance: "exact counts; 1e-6 bounds",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C04",
        title: "Materials and PBR",
        cell_base: 4151,
        outcome: "Material graphs, PBR inputs, variants and compile diagnostics consistent across runtimes.",
        non_goals: "Not a node-graph editor UI (editor domain).",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_material.rs",
        model_symbol: "PbrParams",
        identity_rule: "Material id + variant key (variant_features) identifies a compiled variant; params never keyed by name alone.",
        validation_path: "crates/rm-core/src/render_pack_material.rs",
        validation_symbol: "PbrParams::sanitized",
        validation_check: "range clamp with diagnostics, alpha-mode rules",
        errors: &[
            CdErrorSpec {
                code: "asset_error",
                hint: "fix the out-of-range PBR input named in diagnostics",
                retryable: true,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "variant compile failed; check feature set",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "variants",
            formula: "O(1) BRDF reference eval per sample",
            target: "cost model only: variant count bounded, no GPU ms claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Sanitize PbrParams and read diagnostics",
            "Evaluate eval_brdf at a grazing angle",
            "Derive the variant key with variant_features",
        ],
        owner_role: "render/materials owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Compare shader output vs CPU eval_brdf reference first",
            "Check slot color-space rules before changing params",
            "Escalate variant explosion to C19 budget owner",
        ],
        golden: CdGoldenProducer {
            id: "c04-material-matrix",
            producer_path: "crates/rm-core/src/render_pack_material.rs",
            producer_symbol: "eval_brdf",
            fixture: "PBR parameter matrix BRDF samples",
            tolerance: "1e-5 relative",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C05",
        title: "Textures and samplers",
        cell_base: 4201,
        outcome: "Texture formats, color spaces, sampling, mips and compression correct end to end.",
        non_goals: "Not image authoring or paint tools.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_material.rs",
        model_symbol: "TextureFormatPlan",
        identity_rule: "Texture identity is content hash + slot kind; color space is part of identity, not a display flag.",
        validation_path: "crates/rm-core/src/render_pack_material.rs",
        validation_symbol: "SamplerPlan::sanitized",
        validation_check: "mip chain math, slot color-space rules",
        errors: &[
            CdErrorSpec {
                code: "asset_error",
                hint: "texture decode/format unsupported; re-export",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "sRGB slot received linear data or vice versa",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "texels",
            formula: "mip_chain bytes = sum of level_bytes, ~4/3 base",
            target: "cost model only: bytes counted, upload ms not claimed",
        },
        docs_ref: "docs/ASSETS.md",
        tutorial_steps: &[
            "Plan a TextureFormatPlan and its mip_chain bytes",
            "Sanitize a SamplerPlan",
            "Check slot rules for base-color vs normal maps",
        ],
        owner_role: "render/textures owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Verify format/color-space pair before GPU upload debugging",
            "Check KTX2 path wiring status honestly",
            "Escalate memory overruns to C19",
        ],
        golden: CdGoldenProducer {
            id: "c05-texture-fixtures",
            producer_path: "crates/rm-core/src/render_pack_material.rs",
            producer_symbol: "mip_chain",
            fixture: "format x size mip byte table",
            tolerance: "exact bytes",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C06",
        title: "Lighting",
        cell_base: 4251,
        outcome: "Directional, point, spot, area, ambient and IBL lighting controllable and budgeted.",
        non_goals: "Not lightmap baking farm or GI research.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_lighting.rs",
        model_symbol: "LightPlan",
        identity_rule: "Light id stable per scene; shadow-casting subset selected by select_shadow_lights, not by order.",
        validation_path: "crates/rm-core/src/render_pack_lighting.rs",
        validation_symbol: "select_lights",
        validation_check: "budget selection, finite intensity/range",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "light range/intensity must be finite and positive",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "light budget exceeded; reduce shadow casters",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "lights",
            formula: "O(l) attenuation + budgeted selection",
            target: "cost model only: selected-light count is the budget unit",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Create point/spot LightPlan values",
            "Check distance_attenuation and spot_attenuation falloff",
            "Run select_lights under a small budget",
        ],
        owner_role: "render/lighting owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Compare irradiance_estimate vs rendered scene",
            "Check Kelvin conversion before color complaints",
            "Escalate IBL/probe shader gaps as unimplemented, not bugs",
        ],
        golden: CdGoldenProducer {
            id: "c06-lighting-scenes",
            producer_path: "crates/rm-core/src/render_pack_lighting.rs",
            producer_symbol: "distance_attenuation",
            fixture: "attenuation/spot cone sample table",
            tolerance: "1e-6",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C07",
        title: "Shadows",
        cell_base: 4301,
        outcome: "Stable shadow maps, cascades, filtering and contact shadows, production-ready.",
        non_goals: "Not ray-traced shadows as the default path.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_lighting.rs",
        model_symbol: "cascade_splits",
        identity_rule: "Cascade identity is (light id, cascade index); texel snap keeps it stable across frames.",
        validation_path: "crates/rm-core/src/render_pack_lighting.rs",
        validation_symbol: "shadow_bias",
        validation_check: "slope bias, PCF/PCSS offsets, split monotonicity",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "shadow map allocation failed; lower resolution tier",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "cascade splits must be increasing within near/far",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "cascades",
            formula: "texels = cascades x resolution^2",
            target: "cost model only: texel count, no GPU ms; look verdict is human",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Compute cascade_splits for a camera range",
            "Snap a cascade origin with snap_to_texel",
            "Compare pcf_offsets vs pcss_penumbra widths",
        ],
        owner_role: "render/shadows owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Reproduce acne/peter-panning with bias fixture first",
            "Never claim look quality from llvmpipe frames",
            "Escalate real-GPU check to the user's Vega 7 PC",
        ],
        golden: CdGoldenProducer {
            id: "c07-shadow-golden",
            producer_path: "crates/rm-core/src/render_pack_lighting.rs",
            producer_symbol: "cascade_splits",
            fixture: "cascade split/bias table; image golden spec-only",
            tolerance: "exact splits; image awaiting human verdict",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C08",
        title: "Cameras",
        cell_base: 4351,
        outcome: "Perspective/orthographic cameras, shots, clipping and framing as first-class data.",
        non_goals: "Not camera tracking from video.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_camera.rs",
        model_symbol: "ProjectionPlan",
        identity_rule: "Shot identity is camera id + frame; focal/FOV conversions are pure functions of stored values.",
        validation_path: "crates/rm-core/src/render_pack_camera.rs",
        validation_symbol: "ProjectionPlan::validate",
        validation_check: "near<far, depth ratio, finite FOV",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "near plane must be positive and below far",
                retryable: false,
            },
            CdErrorSpec {
                code: "project_error",
                hint: "stored shot framing references a missing camera",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "cameras",
            formula: "O(1) projection/frustum corners per camera",
            target: "cost model only: per-shot constant work",
        },
        docs_ref: "docs/CAMERA_SYSTEM.md",
        tutorial_steps: &[
            "Build a ProjectionPlan and project_point a known point",
            "Convert focal_mm_to_fov_y_deg and back",
            "Fit bounds with the safe-frame helpers",
        ],
        owner_role: "render/camera owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Check wgpu clip-space convention before changing matrices",
            "Verify DOF CoC against LensPlan math",
            "Escalate anamorphic/tilt-shift as unimplemented scope",
        ],
        golden: CdGoldenProducer {
            id: "c08-camera-conformance",
            producer_path: "crates/rm-core/src/render_pack_camera.rs",
            producer_symbol: "ProjectionPlan::matrix",
            fixture: "projection/framing matrix table",
            tolerance: "1e-6 per element",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C09",
        title: "Culling and LOD",
        cell_base: 4401,
        outcome: "Frustum, occlusion, distance and LOD rules that scale to large scenes.",
        non_goals: "Not visibility authoring or portal systems.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/perf_culling.rs",
        model_symbol: "Frustum",
        identity_rule: "Cull identity is node/mesh id; LOD selection keyed by mesh id + screen fraction, hysteresis state explicit.",
        validation_path: "crates/rm-render/src/perf_culling.rs",
        validation_symbol: "cull_items",
        validation_check: "frustum classify, spatial grid, LOD hysteresis",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "LOD chain distances must be increasing",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "culling input missing world bounds",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "items",
            formula: "O(n) frustum classify; grid/BVH query sublinear model",
            target: "cost model only: items tested vs drawn counted, ms not claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Extract a Frustum from view-projection",
            "Cull a seeded item set and count survivors",
            "Select LOD with hysteresis across a distance sweep",
        ],
        owner_role: "render/perf owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Feed from world evaluation before trusting counts",
            "Compare BVH vs brute force on the fixture",
            "Escalate large-scene bench to perf loop (C19)",
        ],
        golden: CdGoldenProducer {
            id: "c09-culling-bench",
            producer_path: "crates/rm-render/src/perf_culling.rs",
            producer_symbol: "cull_items",
            fixture: "seeded large-scene survivor counts",
            tolerance: "exact counts for seed",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C10",
        title: "Instancing and batching",
        cell_base: 4451,
        outcome: "Repeated geometry/materials render efficiently without losing per-instance identity.",
        non_goals: "Not GPU-driven scene compaction research.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_instancing.rs",
        model_symbol: "plan_instancing",
        identity_rule: "Instance identity survives batching: (batch key, instance index) maps back to node id.",
        validation_path: "crates/rm-render/src/pack_instancing.rs",
        validation_symbol: "count_state_changes",
        validation_check: "draw sort key, state-change counting, overdraw estimate",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "instance buffer submission failed; check caps",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "draw item references unknown mesh/material",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "draws",
            formula: "draws = unique (mesh,material) groups",
            target: "cost model only: draw-call savings counted, GPU ms not claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Plan instancing for repeated DrawItemPlan values",
            "Sort with draw_sort_key and count_state_changes",
            "Read draw_call_savings vs unbatched",
        ],
        owner_role: "render/perf owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Verify identity/picking per instance before shipping batching",
            "Check overdraw_estimate on transparent batches",
            "Escalate submission gaps to host_gpu_consumer owner",
        ],
        golden: CdGoldenProducer {
            id: "c10-instancing-bench",
            producer_path: "crates/rm-render/src/pack_instancing.rs",
            producer_symbol: "plan_instancing",
            fixture: "seeded repeat-scene draw counts",
            tolerance: "exact draw counts",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C11",
        title: "Render graph",
        cell_base: 4501,
        outcome: "Pass dependencies, transients and debug views explicit and testable.",
        non_goals: "Not a general task-graph scheduler.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_graph.rs",
        model_symbol: "RenderGraphPlan",
        identity_rule: "Pass/resource identity is declared name, unique per graph; duplicate names are errors, never merged.",
        validation_path: "crates/rm-render/src/pack_graph.rs",
        validation_symbol: "RenderGraphPlan::compile",
        validation_check: "cycle, read-before-write, lifetime/aliasing plan",
        errors: &[
            CdErrorSpec {
                code: "render_graph_cycle",
                hint: "break the pass dependency cycle named in details",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_graph_duplicate_pass",
                hint: "rename one of the duplicate passes",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "passes",
            formula: "O(p+r) compile; transient bytes via aliasing_plan",
            target: "cost model only: aliased bytes counted, ms not claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Declare passes/resources and compile the graph",
            "Read lifetimes and aliasing_plan savings",
            "Trigger a cycle and read GraphError",
        ],
        owner_role: "render/graph owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Use debug views before editing pass order",
            "Check barrier inference against host_gpu_consumer plan",
            "Escalate feedback passes (read+write same resource) as design errors",
        ],
        golden: CdGoldenProducer {
            id: "c11-graph-snapshots",
            producer_path: "crates/rm-render/src/pack_graph.rs",
            producer_symbol: "RenderGraphPlan::compile",
            fixture: "pass order + aliasing snapshot",
            tolerance: "exact order/bytes",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C12",
        title: "WebGPU backend",
        cell_base: 4551,
        outcome: "Native-quality rendering with capability-aware WebGPU features in the browser.",
        non_goals: "Not WebGPU compute as a general compute platform.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_graph.rs",
        model_symbol: "CapabilityPlan",
        identity_rule: "Backend identity is capability tier + downgrade list; a frame records which tier produced it.",
        validation_path: "crates/rm-render/src/pack_graph.rs",
        validation_symbol: "CapabilityPlan::tier",
        validation_check: "capability tiers with named downgrades",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "WebGPU adapter unavailable; fall back to WebGL2 tier",
                retryable: true,
            },
            CdErrorSpec {
                code: "capability_denied",
                hint: "feature requires a capability the browser denied",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "features",
            formula: "downgrades counted per tier",
            target: "cost model only: no browser fps claimed without a browser run",
        },
        docs_ref: "docs/WEB.md",
        tutorial_steps: &[
            "Classify a capability set into a tier",
            "List named downgrades for the tier",
            "Compare against the WebGL2 fallback tier (C13)",
        ],
        owner_role: "render/web owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Never claim WebGPU pixels from native/llvmpipe runs",
            "Record browser+adapter in every evidence record",
            "Escalate feature-matrix gaps as unmeasured",
        ],
        golden: CdGoldenProducer {
            id: "c12-webgpu-matrix",
            producer_path: "crates/rm-render/src/pack_graph.rs",
            producer_symbol: "CapabilityPlan::downgrades",
            fixture: "tier/downgrade table; frame golden spec-only",
            tolerance: "exact table; frames awaiting browser run",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C13",
        title: "WebGL2 fallback",
        cell_base: 4601,
        outcome: "A documented, usable fallback for browsers without WebGPU, with named quality losses.",
        non_goals: "Not feature parity with WebGPU/native.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_graph.rs",
        model_symbol: "BackendTierPlan",
        identity_rule: "Fallback identity is explicit tier tag on every frame/report; never silently substituted.",
        validation_path: "crates/rm-render/src/pack_graph.rs",
        validation_symbol: "BackendTierPlan::WebGl2Fallback",
        validation_check: "named downgrades per fallback tier",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "WebGL2 context creation failed in this browser",
                retryable: true,
            },
            CdErrorSpec {
                code: "capability_denied",
                hint: "effect unavailable on fallback tier; see downgrade list",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "downgrades",
            formula: "quality losses enumerated, not hidden",
            target: "cost model only: comparison report spec, no fps claimed",
        },
        docs_ref: "docs/WEB.md",
        tutorial_steps: &[
            "Select the WebGL2 fallback tier",
            "Read its named downgrades",
            "Plan the same graph on both tiers and diff downgrades",
        ],
        owner_role: "render/web owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Label every fallback frame with its tier",
            "Compare against WebGPU only from real browser runs",
            "Escalate silent-substitution bugs as honesty violations",
        ],
        golden: CdGoldenProducer {
            id: "c13-fallback-comparison",
            producer_path: "crates/rm-render/src/pack_graph.rs",
            producer_symbol: "BackendTierPlan",
            fixture: "tier comparison table; frames spec-only",
            tolerance: "exact table; frames awaiting browser run",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C14",
        title: "Post-processing",
        cell_base: 4651,
        outcome: "Bloom, DOF, blur, grading and effects composable and deterministic.",
        non_goals: "Not a compositing node editor (finishing domain).",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_post.rs",
        model_symbol: "bloom_chain",
        identity_rule: "Effect identity is (pass name, parameter hash); chain order is data, not code order.",
        validation_path: "crates/rm-render/src/pack_post.rs",
        validation_symbol: "gaussian_kernel",
        validation_check: "kernel normalization, soft-knee threshold, CoC taps",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "effect parameter out of range; see hint bounds",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "post pass allocation failed at this resolution",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "passes",
            formula: "bloom chain levels = log2(resolution) model",
            target: "cost model only: pass/texel counts, GPU ms not claimed",
        },
        docs_ref: "docs/FINISHING.md",
        tutorial_steps: &[
            "Build a bloom_chain and threshold with soft knee",
            "Check gaussian_kernel weights sum to one",
            "Compute DOF gather taps from DofPlan",
        ],
        owner_role: "render/post owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Compare CPU tap math before shader debugging",
            "SSR/SSAO execution is unimplemented scope, say so",
            "Escalate golden-scene look verdicts to human eyes",
        ],
        golden: CdGoldenProducer {
            id: "c14-post-golden",
            producer_path: "crates/rm-render/src/pack_post.rs",
            producer_symbol: "bloom_chain",
            fixture: "bloom/DOF tap tables; scene golden spec-only",
            tolerance: "1e-6 taps; image awaiting verdict",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C15",
        title: "Color management",
        cell_base: 4701,
        outcome: "Working, display and output color spaces coherent end to end.",
        non_goals: "Not display calibration hardware control.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-core/src/render_pack_color.rs",
        model_symbol: "ColorSpacePlan",
        identity_rule: "Every color value carries its space tag; conversion identity is (from,to,tonemapper).",
        validation_path: "crates/rm-core/src/render_pack_color.rs",
        validation_symbol: "gamut_clamp_soft",
        validation_check: "sRGB/linear round-trip, gamut clamp, PQ/HDR10 metadata",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "unknown color space tag on input",
                retryable: false,
            },
            CdErrorSpec {
                code: "export_failed",
                hint: "output color conversion failed for target space",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "pixels",
            formula: "O(1) per-pixel conversion model; LUT trilinear",
            target: "cost model only: per-pixel ops, no throughput claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Round-trip srgb_to_linear/linear_to_srgb",
            "Tone-map with Reinhard/ACES/AgX-approx",
            "Check in_srgb_gamut and soft clamp behavior",
        ],
        owner_role: "render/color owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Verify pipeline adoption end to end before blaming LUTs",
            "Display calibration proof needs real display, label it",
            "Escalate HDR metadata mismatches with the exact tag pair",
        ],
        golden: CdGoldenProducer {
            id: "c15-color-roundtrip",
            producer_path: "crates/rm-core/src/render_pack_color.rs",
            producer_symbol: "rgb_srgb_to_linear",
            fixture: "round-trip + tonemapper sample table",
            tolerance: "1e-6 round-trip",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C16",
        title: "Particles and effects",
        cell_base: 4751,
        outcome: "Particle, trail, beam and effect primitives production-ready and seeded.",
        non_goals: "Not fluid simulation (D17 owns destruction particles).",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_post.rs",
        model_symbol: "spawn_cone",
        identity_rule: "Effect identity is emitter id + seed; replay identity is seed + step count.",
        validation_path: "crates/rm-render/src/pack_post.rs",
        validation_symbol: "step_particles",
        validation_check: "seeded spawn, trail/beam ribbon geometry",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "emitter rate/lifetime must be positive",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "particle budget exceeded; lower effect tier",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "particles",
            formula: "O(p) step; tier caps counted",
            target: "cost model only: particle counts per tier, ms not claimed",
        },
        docs_ref: "docs/RENDERING.md",
        tutorial_steps: &[
            "Spawn a seeded cone with spawn_cone",
            "Step particles and check determinism by seed",
            "Build trail_ribbon and beam_quad geometry",
        ],
        owner_role: "render/effects owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Reproduce by seed before changing forces",
            "GPU particle pass is unimplemented; CPU model is reference",
            "Escalate editor emitter authoring to editor domain",
        ],
        golden: CdGoldenProducer {
            id: "c16-effect-scenes",
            producer_path: "crates/rm-render/src/pack_post.rs",
            producer_symbol: "step_particles",
            fixture: "seeded particle state hash",
            tolerance: "exact hash for seed",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "C17",
        title: "Terrain and environment",
        cell_base: 4801,
        outcome: "Ground, sky, fog, IBL and terrain contexts support placement and atmosphere.",
        non_goals: "Not open-world streaming terrain engine.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_post.rs",
        model_symbol: "FogPlan",
        identity_rule: "Environment identity is preset id + parameter hash; heightfield samples keyed by grid coordinate.",
        validation_path: "crates/rm-render/src/pack_post.rs",
        validation_symbol: "height_fog_factor",
        validation_check: "fog/height-fog factor, sky gradient, heightfield normal",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "fog density/height range invalid",
                retryable: false,
            },
            CdErrorSpec {
                code: "asset_error",
                hint: "environment/heightfield asset missing",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "samples",
            formula: "O(1) fog/sky sample; heightfield O(1) bilinear model",
            target: "cost model only: sample counts, ms not claimed",
        },
        docs_ref: "docs/WORLD_MODEL.md",
        tutorial_steps: &[
            "Evaluate FogPlan factor at several depths",
            "Sample sky gradient and heightfield normal",
            "Compare height fog vs linear fog falloff",
        ],
        owner_role: "render/environment owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Terrain LOD/splat is unimplemented scope, say so",
            "IBL capture needs real scene proof",
            "Escalate acceptance-scene look verdict to human",
        ],
        golden: CdGoldenProducer {
            id: "c17-environment-scene",
            producer_path: "crates/rm-render/src/pack_post.rs",
            producer_symbol: "height_fog_factor",
            fixture: "fog/sky sample table; scene spec-only",
            tolerance: "1e-6 samples",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C18",
        title: "Text and 2D overlays",
        cell_base: 4851,
        outcome: "2D/3D text and overlays render with correct shaping (incl. Bangla) and compositing.",
        non_goals: "Not a full UI toolkit.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_instancing.rs",
        model_symbol: "pack_glyph_atlas",
        identity_rule: "Glyph identity is (font id, glyph id, size bucket); overlay batch identity preserves draw order.",
        validation_path: "crates/rm-render/src/pack_instancing.rs",
        validation_symbol: "plan_overlay_batches",
        validation_check: "glyph atlas shelf packing, SDF distance range",
        errors: &[
            CdErrorSpec {
                code: "asset_error",
                hint: "font asset missing or shaping failed",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "overlay batch references unknown glyph",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "glyphs",
            formula: "atlas shelves O(g log g) packing model",
            target: "cost model only: glyph/batch counts, ms not claimed",
        },
        docs_ref: "docs/SUBTITLES.md",
        tutorial_steps: &[
            "Pack glyphs with pack_glyph_atlas",
            "Plan overlay batches preserving order",
            "Check sdf_distance_range for the size bucket",
        ],
        owner_role: "render/text owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Bangla conjunct shaping proof needs shaped fixtures, not Latin samples",
            "Check atlas overflow before blaming shaping",
            "Escalate overlay renderer wiring status honestly",
        ],
        golden: CdGoldenProducer {
            id: "c18-text-golden",
            producer_path: "crates/rm-render/src/pack_instancing.rs",
            producer_symbol: "pack_glyph_atlas",
            fixture: "atlas packing table; Bangla frame spec-only",
            tolerance: "exact packing; frame awaiting shaping proof",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C19",
        title: "Performance and GPU memory",
        cell_base: 4901,
        outcome: "Frame time, draw calls, memory and uploads have budgets and telemetry.",
        non_goals: "Not performance claims without measured hardware runs.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_instancing.rs",
        model_symbol: "FrameCostPlan",
        identity_rule: "Budget identity is (scene hash, tier, environment class); software evidence never relabelled as GPU.",
        validation_path: "crates/rm-render/src/pack_instancing.rs",
        validation_symbol: "FrameCostPlan::budget_violations",
        validation_check: "frame-cost budget violations, overdraw, aliasing bytes",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "frame budget exceeded; violations list the passes",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "budget target must be positive and labelled by environment",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "frames",
            formula: "percentiles over >=30 samples after warmup (perf loop)",
            target: "cost model + loop spec only: Vega 7 numbers blocked-human",
        },
        docs_ref: "docs/HEADLESS_RENDERING.md",
        tutorial_steps: &[
            "Build a FrameCostPlan and read budget_violations",
            "Run the perf-loop judge over injected samples",
            "Check software-environment samples stay Undecidable for GPU criteria",
        ],
        owner_role: "render/perf owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "llvmpipe numbers gate correctness/RSS/hash only",
            "Baselines admitted only from hardware evidence",
            "Escalate measured baselines to user's Vega 7 PC",
        ],
        golden: CdGoldenProducer {
            id: "c19-perf-dashboard",
            producer_path: "crates/rm-render/src/perf_bench.rs",
            producer_symbol: "standard_suite",
            fixture: "bench suite spec + judge verdicts; dashboard spec-only",
            tolerance: "exact verdicts on injected samples",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
    CdEvidence {
        ws: "C20",
        title: "Renderer verification",
        cell_base: 4951,
        outcome: "Native/WebGPU/WebGL2 behavior compared and documented honestly.",
        non_goals: "Not a substitute for real-device/browser runs.",
        target_user: "3D scene author / renderer integrator",
        model_path: "crates/rm-render/src/pack_graph.rs",
        model_symbol: "DebugViewPlan",
        identity_rule: "Comparison identity is (scene hash, backend tier, environment label) triple, always recorded.",
        validation_path: "crates/rm-render/src/host_timestamp.rs",
        validation_symbol: "decode_timestamps",
        validation_check: "timestamp decode honesty, debug views, CPU BRDF reference",
        errors: &[
            CdErrorSpec {
                code: "render_failed",
                hint: "backend produced no frame; record tier+environment",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "comparison inputs differ in scene hash or tier",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "backends",
            formula: "matrix cells = scenes x tiers",
            target: "cost model only: matrix completeness counted, quality not claimed",
        },
        docs_ref: "docs/HEADLESS_RENDERING.md",
        tutorial_steps: &[
            "List DebugViewPlan views for a graph",
            "Decode timestamp ticks incl. unsupported case",
            "Build a tier comparison row with environment label",
        ],
        owner_role: "render/verification owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Software frames never prove GPU/browser behavior",
            "Missing matrix cells stay Missing, never inferred",
            "Escalate real-run matrix to hardware/browser owners",
        ],
        golden: CdGoldenProducer {
            id: "c20-compat-matrix",
            producer_path: "crates/rm-render/src/host_timestamp.rs",
            producer_symbol: "timing_report_lines",
            fixture: "matrix row + labelled timing lines",
            tolerance: "exact labels; cells awaiting real runs",
            state: CdGoldenState::AwaitingVerdict,
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_structurally_honest() {
        assert_eq!(
            validate_cd_evidence(CD_RENDER_EVIDENCE, 4001),
            Vec::<String>::new()
        );
    }

    #[test]
    fn twenty_workstreams_sequential_ranges() {
        assert_eq!(CD_RENDER_EVIDENCE.len(), 20);
        assert_eq!(CD_RENDER_EVIDENCE[0].ws, "C01");
        assert_eq!(CD_RENDER_EVIDENCE[19].ws, "C20");
        assert_eq!(CD_RENDER_EVIDENCE[19].cell(50), 5000);
    }

    #[test]
    fn claimed_cells_are_the_nine_dimensions() {
        let cells = CD_RENDER_EVIDENCE[0].claimed_cells();
        assert_eq!(cells[0], 4001);
        assert_eq!(cells[8], 4050);
        let total: usize = CD_RENDER_EVIDENCE
            .iter()
            .map(|r| r.claimed_cells().len())
            .sum();
        assert_eq!(total, 180);
    }

    #[test]
    fn cost_models_labelled_and_owners_unnamed() {
        for r in CD_RENDER_EVIDENCE {
            assert_eq!(r.cost.kind, CdCostKind::ModelNotMeasured);
            assert!(r.owner_person.is_none());
            assert!(r.errors.len() >= 2);
            assert!(r.tutorial_steps.len() >= 3);
            assert!(r.runbook_steps.len() >= 3);
        }
    }

    #[test]
    fn golden_producers_are_specs_not_fixtures() {
        for r in CD_RENDER_EVIDENCE {
            assert!(matches!(
                r.golden.state,
                CdGoldenState::SpecOnly | CdGoldenState::AwaitingVerdict
            ));
            assert!(r.golden.producer_path.starts_with("crates/"));
        }
    }

    #[test]
    fn validator_catches_tampering() {
        let mut bad = CD_RENDER_EVIDENCE.to_vec();
        bad[3].cell_base += 1;
        assert!(!validate_cd_evidence(&bad, 4001).is_empty());
    }

    #[test]
    fn phase_e_refs_exist_in_tree() {
        // Integrator audit: D02/D09/D26 refs must resolve to
        // real files/symbols in CI, not just non-empty text.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for record in CD_RENDER_EVIDENCE {
            for (path, symbol) in [
                (record.model_path, record.model_symbol),
                (record.validation_path, record.validation_symbol),
            ] {
                let text = std::fs::read_to_string(root.join(path))
                    .unwrap_or_else(|e| panic!("{} {path}: {e}", record.ws));
                let base = symbol.rsplit("::").next().unwrap_or(symbol);
                assert!(text.contains(base), "{} {path} lacks {symbol}", record.ws);
            }
            assert!(
                root.join(record.docs_ref).exists(),
                "{} {}",
                record.ws,
                record.docs_ref
            );
            assert!(record.tutorial_steps.len() >= 3, "{}", record.ws);
        }
    }
}
