//! Write-only domain C catalog: RM-4001..5000 accounting.
//!
//! Prior packs counted 264 C cells (Phase E D01/D02/D03/D09/D10/D26
//! x20 = 120; Phase F D11/D21/D25 x20 + D23 non-table x12 + D13 x5
//! + D34 x3 + D35 x2 = 82; Phase G D22/D24/D49 x20 + D12 C09/C10
//! = 62). Phase H (`mega/h-cdef`, unmerged at writing) claims
//! D15/D20/D27 x20 = 60. This pack writes code for every other
//! cell: 676 remaining. Nothing here closes a cell by itself:
//! modules are unwired, tests unrun, and D50 / hardware D12 /
//! table D23 stay blocked-human even after wiring (see
//! `docs/mega/w-c-cells.md`).

/// One C workstream with the concrete nouns the surface, govern
/// and runtime packs build on. Values are per-workstream facts
/// (entity, unit, panel, formats, budgets), not seeded filler:
/// validators reject duplicates and non-positive budgets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WriteCWs {
    pub code: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
    pub name_bn: &'static str,
    pub entity: &'static str,
    pub unit: &'static str,
    pub panel: &'static str,
    pub overlay: &'static str,
    pub commands: [&'static str; 3],
    pub import_format: &'static str,
    pub export_format: &'static str,
    pub dcc_node: &'static str,
    pub preset: &'static str,
    /// Frame/job budget in milliseconds for D12 judging.
    pub budget_ms: f64,
    /// Memory budget in MiB for D13 accounting.
    pub budget_mib: u64,
    /// True when D12 proof must come from real hardware
    /// (C19 GPU memory, C20 backend comparison).
    pub hardware_perf: bool,
    /// True for the 8 table-only D23 workstreams whose image
    /// golden still awaits a human/hardware verdict.
    pub table_golden: bool,
}

pub const WRITE_C_WS: [WriteCWs; 20] = [
    WriteCWs {
        code: "C01",
        slug: "scene-graph",
        name: "Scene graph",
        name_bn: "দৃশ্য গ্রাফ",
        entity: "node",
        unit: "nodes",
        panel: "Outliner",
        overlay: "hierarchy-lines",
        commands: ["add_node", "reparent_node", "instantiate_prefab"],
        import_format: "gltf-scene",
        export_format: "ron-scene",
        dcc_node: "gltf:Node",
        preset: "empty-stage",
        budget_ms: 1.0,
        budget_mib: 64,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C02",
        slug: "transform-hierarchy",
        name: "Transform hierarchy",
        name_bn: "রূপান্তর শ্রেণিবিন্যাস",
        entity: "transform",
        unit: "transforms",
        panel: "Inspector: Transform",
        overlay: "gizmo-axes",
        commands: ["set_trs", "set_pivot", "bake_world"],
        import_format: "gltf-node-trs",
        export_format: "ron-trs",
        dcc_node: "usd:Xform",
        preset: "identity-rig",
        budget_ms: 0.5,
        budget_mib: 32,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C03",
        slug: "geometry-mesh",
        name: "Geometry and mesh",
        name_bn: "জ্যামিতি ও মেশ",
        entity: "mesh",
        unit: "triangles",
        panel: "Mesh Inspector",
        overlay: "wireframe",
        commands: ["import_mesh", "decimate_mesh", "compute_tangents"],
        import_format: "gltf-mesh",
        export_format: "glb-mesh",
        dcc_node: "gltf:Mesh",
        preset: "unit-cube",
        budget_ms: 4.0,
        budget_mib: 512,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C04",
        slug: "materials-pbr",
        name: "Materials and PBR",
        name_bn: "উপাদান ও পিবিআর",
        entity: "material",
        unit: "materials",
        panel: "Material Graph",
        overlay: "material-preview",
        commands: ["set_pbr", "add_graph_node", "compile_variant"],
        import_format: "gltf-material",
        export_format: "ron-material",
        dcc_node: "gltf:Material",
        preset: "matte-clay",
        budget_ms: 2.0,
        budget_mib: 128,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C05",
        slug: "textures-samplers",
        name: "Textures and samplers",
        name_bn: "টেক্সচার ও স্যাম্পলার",
        entity: "texture",
        unit: "texels",
        panel: "Texture Inspector",
        overlay: "uv-checker",
        commands: ["import_texture", "set_sampler", "build_mips"],
        import_format: "ktx2",
        export_format: "ktx2",
        dcc_node: "gltf:Texture",
        preset: "checker-1k",
        budget_ms: 3.0,
        budget_mib: 1024,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C06",
        slug: "lighting",
        name: "Lighting",
        name_bn: "আলোকসজ্জা",
        entity: "light",
        unit: "lights",
        panel: "Lighting",
        overlay: "light-gizmos",
        commands: ["add_light", "set_ibl", "bake_probes"],
        import_format: "gltf-lights-punctual",
        export_format: "ron-lights",
        dcc_node: "usd:SphereLight",
        preset: "three-point",
        budget_ms: 2.0,
        budget_mib: 256,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C07",
        slug: "shadows",
        name: "Shadows",
        name_bn: "ছায়া",
        entity: "shadow-cascade",
        unit: "cascades",
        panel: "Shadows",
        overlay: "cascade-tint",
        commands: ["set_cascades", "set_shadow_bias", "set_filter"],
        import_format: "ron-shadow",
        export_format: "ron-shadow",
        dcc_node: "usd:ShadowAPI",
        preset: "sun-4cascade",
        budget_ms: 3.0,
        budget_mib: 256,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C08",
        slug: "cameras",
        name: "Cameras",
        name_bn: "ক্যামেরা",
        entity: "camera",
        unit: "shots",
        panel: "Camera",
        overlay: "safe-frame",
        commands: ["set_lens", "frame_bounds", "set_dof"],
        import_format: "gltf-camera",
        export_format: "ron-camera",
        dcc_node: "gltf:Camera",
        preset: "hero-35mm",
        budget_ms: 0.5,
        budget_mib: 16,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C09",
        slug: "culling-lod",
        name: "Culling and LOD",
        name_bn: "কালিং ও এলওডি",
        entity: "lod-chain",
        unit: "drawables",
        panel: "Culling",
        overlay: "bounds-boxes",
        commands: ["set_lod_chain", "set_cull_margin", "bake_occluders"],
        import_format: "ron-lod",
        export_format: "ron-lod",
        dcc_node: "usd:LOD",
        preset: "distance-3lod",
        budget_ms: 1.5,
        budget_mib: 128,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C10",
        slug: "instancing-batching",
        name: "Instancing and batching",
        name_bn: "ইনস্ট্যান্সিং ও ব্যাচিং",
        entity: "instance-batch",
        unit: "instances",
        panel: "Batching",
        overlay: "batch-tint",
        commands: ["build_batches", "set_instance_cap", "compact_draws"],
        import_format: "gltf-ext-mesh-gpu-instancing",
        export_format: "ron-batches",
        dcc_node: "gltf:EXT_mesh_gpu_instancing",
        preset: "forest-10k",
        budget_ms: 1.5,
        budget_mib: 256,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C11",
        slug: "render-graph",
        name: "Render graph",
        name_bn: "রেন্ডার গ্রাফ",
        entity: "pass",
        unit: "passes",
        panel: "Render Graph",
        overlay: "pass-timeline",
        commands: ["add_pass", "set_transient", "set_debug_view"],
        import_format: "ron-graph",
        export_format: "ron-graph",
        dcc_node: "usd:RenderPass",
        preset: "forward-plus",
        budget_ms: 1.0,
        budget_mib: 512,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C12",
        slug: "webgpu-backend",
        name: "WebGPU backend",
        name_bn: "ওয়েবজিপিইউ ব্যাকএন্ড",
        entity: "adapter",
        unit: "features",
        panel: "Backend",
        overlay: "feature-matrix",
        commands: ["negotiate_features", "set_limits", "capture_frame"],
        import_format: "webgpu-adapter-info",
        export_format: "ron-backend-report",
        dcc_node: "webgpu:GPUAdapter",
        preset: "webgpu-baseline",
        budget_ms: 8.0,
        budget_mib: 1024,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C13",
        slug: "webgl2-fallback",
        name: "WebGL2 fallback",
        name_bn: "ওয়েবজিএল২ ফলব্যাক",
        entity: "fallback-plan",
        unit: "downgrades",
        panel: "Backend: Fallback",
        overlay: "downgrade-badges",
        commands: [
            "plan_downgrades",
            "strip_shader_features",
            "compare_fallback",
        ],
        import_format: "webgl2-caps",
        export_format: "ron-fallback-report",
        dcc_node: "webgl2:WebGL2RenderingContext",
        preset: "webgl2-safe",
        budget_ms: 12.0,
        budget_mib: 512,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C14",
        slug: "post-processing",
        name: "Post-processing",
        name_bn: "পোস্ট-প্রসেসিং",
        entity: "post-effect",
        unit: "effects",
        panel: "Post Stack",
        overlay: "effect-split",
        commands: ["add_effect", "set_grade", "set_bloom"],
        import_format: "ron-post",
        export_format: "ron-post",
        dcc_node: "usd:RenderSettings",
        preset: "film-soft",
        budget_ms: 4.0,
        budget_mib: 512,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C15",
        slug: "color-management",
        name: "Color management",
        name_bn: "রঙ ব্যবস্থাপনা",
        entity: "color-space",
        unit: "swatches",
        panel: "Color",
        overlay: "gamut-plot",
        commands: ["set_working_space", "set_output_space", "apply_lut"],
        import_format: "icc-profile",
        export_format: "ron-color",
        dcc_node: "ocio:ColorSpace",
        preset: "aces-srgb",
        budget_ms: 1.0,
        budget_mib: 64,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C16",
        slug: "particles-effects",
        name: "Particles and effects",
        name_bn: "কণা ও ইফেক্ট",
        entity: "emitter",
        unit: "particles",
        panel: "Emitters",
        overlay: "emitter-cones",
        commands: ["add_emitter", "set_spawn", "set_trail"],
        import_format: "ron-emitter",
        export_format: "ron-emitter",
        dcc_node: "usd:PointInstancer",
        preset: "sparks",
        budget_ms: 3.0,
        budget_mib: 256,
        hardware_perf: false,
        table_golden: false,
    },
    WriteCWs {
        code: "C17",
        slug: "terrain-environment",
        name: "Terrain and environment",
        name_bn: "ভূখণ্ড ও পরিবেশ",
        entity: "terrain",
        unit: "height-samples",
        panel: "Environment",
        overlay: "height-tint",
        commands: ["import_heightfield", "set_splat", "set_sky"],
        import_format: "heightmap-png",
        export_format: "ron-terrain",
        dcc_node: "usd:Mesh-terrain",
        preset: "river-valley",
        budget_ms: 4.0,
        budget_mib: 512,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C18",
        slug: "text-overlays",
        name: "Text and 2D overlays",
        name_bn: "পাঠ্য ও ওভারলে",
        entity: "text-run",
        unit: "glyphs",
        panel: "Overlays",
        overlay: "glyph-boxes",
        commands: ["add_text", "set_font", "layout_overlay"],
        import_format: "ttf-otf",
        export_format: "ron-overlay",
        dcc_node: "usd:GeomText",
        preset: "subtitle-bn-en",
        budget_ms: 1.0,
        budget_mib: 64,
        hardware_perf: false,
        table_golden: true,
    },
    WriteCWs {
        code: "C19",
        slug: "perf-gpu-memory",
        name: "Performance and GPU memory",
        name_bn: "কর্মক্ষমতা ও জিপিইউ মেমরি",
        entity: "budget",
        unit: "frame-ms",
        panel: "Performance",
        overlay: "frame-graph",
        commands: ["set_budget", "capture_timestamps", "trim_memory"],
        import_format: "ron-budget",
        export_format: "ron-perf-report",
        dcc_node: "webgpu:GPUQuerySet",
        preset: "60fps-vega7",
        budget_ms: 16.7,
        budget_mib: 2048,
        hardware_perf: true,
        table_golden: true,
    },
    WriteCWs {
        code: "C20",
        slug: "renderer-verification",
        name: "Renderer verification",
        name_bn: "রেন্ডারার যাচাই",
        entity: "comparison",
        unit: "backends",
        panel: "Verification",
        overlay: "diff-heatmap",
        commands: ["compare_backends", "record_golden", "judge_matrix"],
        import_format: "ron-golden-manifest",
        export_format: "ron-verify-report",
        dcc_node: "ci:golden-manifest",
        preset: "native-webgpu-webgl2",
        budget_ms: 16.7,
        budget_mib: 1024,
        hardware_perf: true,
        table_golden: true,
    },
];

pub fn write_c_ws(code: &str) -> Option<&'static WriteCWs> {
    WRITE_C_WS.iter().find(|w| w.code == code)
}

pub fn write_c_index(code: &str) -> Option<usize> {
    WRITE_C_WS.iter().position(|w| w.code == code)
}

/// RM cell number for workstream index 0..20 and dimension 1..=50.
pub fn write_c_cell_id(ws_index: usize, dim: u8) -> Option<u32> {
    if ws_index >= 20 || !(1..=50).contains(&dim) {
        return None;
    }
    Some(4000 + (ws_index as u32) * 50 + u32::from(dim))
}

/// Cells already counted by Phases E/F/G (see module docs).
pub fn write_c_counted(ws_index: usize, dim: u8) -> bool {
    let code = match WRITE_C_WS.get(ws_index) {
        Some(w) => w.code,
        None => return false,
    };
    match dim {
        1 | 2 | 3 | 9 | 10 | 26 => true,          // Phase E
        11 | 21 | 25 => true,                     // Phase F base
        22 | 24 | 49 => true,                     // Phase G floor
        23 => !WRITE_C_WS[ws_index].table_golden, // Phase F non-table
        12 => matches!(code, "C09" | "C10"),      // Phase G measured
        13 => matches!(code, "C05" | "C09" | "C10" | "C11" | "C19"),
        34 => matches!(code, "C12" | "C13" | "C19"),
        35 => matches!(code, "C14" | "C19"),
        _ => false,
    }
}

/// Cells claimed by the unmerged Phase H branch; not re-claimed.
pub fn write_c_h_pending(dim: u8) -> bool {
    matches!(dim, 15 | 20 | 27)
}

/// Dimensions this pack writes code for, per workstream.
pub fn write_c_remaining_dims(ws_index: usize) -> Vec<u8> {
    (1..=50u8)
        .filter(|d| !write_c_counted(ws_index, *d) && !write_c_h_pending(*d))
        .collect()
}

/// Why a remaining cell cannot close on code + CI alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCBlocked {
    None,
    /// D50: a named person must own the runbook.
    NamedOwner,
    /// D12 for C19/C20: measured on the user's Vega 7 / browsers.
    HardwareMeasurement,
    /// D23 table-only: human image verdict on real hardware.
    HumanImageVerdict,
}

pub fn write_c_blocked(ws_index: usize, dim: u8) -> WriteCBlocked {
    let ws = match WRITE_C_WS.get(ws_index) {
        Some(w) => w,
        None => return WriteCBlocked::None,
    };
    match dim {
        50 => WriteCBlocked::NamedOwner,
        12 if ws.hardware_perf => WriteCBlocked::HardwareMeasurement,
        23 if ws.table_golden => WriteCBlocked::HumanImageVerdict,
        _ => WriteCBlocked::None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCAccounting {
    pub counted: usize,
    pub h_pending: usize,
    pub remaining: usize,
    pub blocked_human: usize,
}

pub fn write_c_accounting() -> WriteCAccounting {
    let mut a = WriteCAccounting {
        counted: 0,
        h_pending: 0,
        remaining: 0,
        blocked_human: 0,
    };
    for i in 0..20 {
        for d in 1..=50u8 {
            if write_c_counted(i, d) {
                a.counted += 1;
            } else if write_c_h_pending(d) {
                a.h_pending += 1;
            } else {
                a.remaining += 1;
                if write_c_blocked(i, d) != WriteCBlocked::None {
                    a.blocked_human += 1;
                }
            }
        }
    }
    a
}

/// Catalog self-check: unique codes/slugs/commands, sane budgets,
/// Bangla label present, partition of the 1,000 cells exact.
pub fn write_c_validate_catalog() -> Vec<String> {
    let mut issues = Vec::new();
    for (i, w) in WRITE_C_WS.iter().enumerate() {
        if WRITE_C_WS.iter().filter(|x| x.code == w.code).count() != 1 {
            issues.push(format!("duplicate code {}", w.code));
        }
        if WRITE_C_WS.iter().filter(|x| x.slug == w.slug).count() != 1 {
            issues.push(format!("duplicate slug {}", w.slug));
        }
        if w.budget_ms <= 0.0 || !w.budget_ms.is_finite() || w.budget_mib == 0 {
            issues.push(format!("{} non-positive budget", w.code));
        }
        if w.name_bn.is_empty() || w.commands.iter().any(|c| c.is_empty()) {
            issues.push(format!("{} missing label/command", w.code));
        }
        if write_c_cell_id(i, 1) != Some(4001 + (i as u32) * 50) {
            issues.push(format!("{} cell range drift", w.code));
        }
    }
    let a = write_c_accounting();
    if a.counted + a.h_pending + a.remaining != 1000 {
        issues.push("cell partition is not 1000".to_string());
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounting_partition_is_exact() {
        let a = write_c_accounting();
        assert_eq!(a.counted, 264);
        assert_eq!(a.h_pending, 60);
        assert_eq!(a.remaining, 676);
        // D50 x20 + hardware D12 x2 + table D23 x8.
        assert_eq!(a.blocked_human, 30);
    }

    #[test]
    fn cell_ids_span_rm4001_to_5000() {
        assert_eq!(write_c_cell_id(0, 1), Some(4001));
        assert_eq!(write_c_cell_id(19, 50), Some(5000));
        assert_eq!(write_c_cell_id(20, 1), None);
        assert_eq!(write_c_cell_id(0, 0), None);
        assert_eq!(write_c_cell_id(0, 51), None);
    }

    #[test]
    fn remaining_dims_never_overlap_counted_or_h() {
        for i in 0..20 {
            for d in write_c_remaining_dims(i) {
                assert!(!write_c_counted(i, d));
                assert!(!write_c_h_pending(d));
            }
        }
        // C01: 50 - 6E - 3F - 3G - D23 - 3H = 34 remaining.
        assert_eq!(write_c_remaining_dims(0).len(), 34);
        // C19 counted extras D13/D34/D35, table D23 open: 32.
        assert_eq!(write_c_remaining_dims(18).len(), 32);
    }

    #[test]
    fn catalog_validates_clean() {
        assert!(write_c_validate_catalog().is_empty());
        assert_eq!(write_c_ws("C07").map(|w| w.table_golden), Some(true));
        assert_eq!(write_c_index("C20"), Some(19));
        assert!(write_c_ws("C21").is_none());
    }
}
