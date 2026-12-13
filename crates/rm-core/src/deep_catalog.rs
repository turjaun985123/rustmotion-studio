//! Phase D deepening pack 2 — catalog of Plan 3 domains A-H,
//! the 31 target dimensions (D01-D03, D09-D20, D31-D46), domain
//! profiles, domain-specific record validators, and the
//! prior-claim exclusion table.
//!
//! Honesty contract: a cell is *deep-claimed* here only when it
//! was not already claimed in `docs/mega/*-cells.md` on main
//! `8cdb630` (Phase A/B model claims + Phase C surfaces; the
//! Phase C counted surfaces are D04-D07/D29/D30, outside this
//! pack's dimensions) and a dimension engine in
//! `deep_schema` / `deep_runtime` / `deep_harden` /
//! `deep_extend` passes its canonical conformance input for
//! that workstream (see `deep_conformance`). Deep-claimed =
//! model evidence pending integrator wiring + CI; it is not
//! ledger closure and counts zero until CI is green.
//!
//! `PRIOR_CLAIMED_MASKS` was derived by parsing every
//! `docs/mega/*-cells.md` claimed-dimension row on `8cdb630`,
//! plus the render pack's D02/D09/D10/D11 subset across
//! C01-C20, the editor pack's touched D02/D09/D11/D13/D17/D18
//! across E01-E20, plugin H06/H07 M/P rows, and c-exec's
//! explicit G06/G07/G08 x D32, G09/G14 x D18/D39,
//! H06 x D14/D15/D40/D44, C19 x D12/D16. Three cells are
//! excluded as not-applicable/blocked in the plugin map and
//! are never deep-claimed: H06 x D32 (N), H07 x D32 (N),
//! H07 x D37 (B, paid marketplace).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Domain {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

impl Domain {
    pub fn letter(self) -> char {
        match self {
            Domain::A => 'A',
            Domain::B => 'B',
            Domain::C => 'C',
            Domain::D => 'D',
            Domain::E => 'E',
            Domain::F => 'F',
            Domain::G => 'G',
            Domain::H => 'H',
        }
    }
    /// RM range base: A=2001, B=3001, ..., H=9001.
    pub fn base(self) -> u32 {
        2001 + (self as u32) * 1000
    }
    pub fn all() -> [Domain; 8] {
        [
            Domain::A,
            Domain::B,
            Domain::C,
            Domain::D,
            Domain::E,
            Domain::F,
            Domain::G,
            Domain::H,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workstream {
    pub domain: Domain,
    /// 1..=20 within the domain.
    pub index: u8,
    pub name: &'static str,
}

impl Workstream {
    pub fn code(&self) -> String {
        format!("{}{:02}", self.domain.letter(), self.index)
    }
    /// RM cell id for a dimension number (1..=50).
    pub fn cell(&self, dimension: u8) -> u32 {
        self.domain.base() + (u32::from(self.index) - 1) * 50 + u32::from(dimension) - 1
    }
    /// Position 0..160 in `WORKSTREAMS`.
    pub fn ordinal(&self) -> usize {
        (self.domain as usize) * 20 + usize::from(self.index) - 1
    }
}

pub const WORKSTREAMS: [Workstream; 160] = [
    Workstream {
        domain: Domain::A,
        index: 1,
        name: "Agent skill routing and discovery",
    },
    Workstream {
        domain: Domain::A,
        index: 2,
        name: "Natural-language production intent",
    },
    Workstream {
        domain: Domain::A,
        index: 3,
        name: "Agent planning and decomposition",
    },
    Workstream {
        domain: Domain::A,
        index: 4,
        name: "Typed command synthesis",
    },
    Workstream {
        domain: Domain::A,
        index: 5,
        name: "RMScript generation and repair",
    },
    Workstream {
        domain: Domain::A,
        index: 6,
        name: "Visual grounding and reference analysis",
    },
    Workstream {
        domain: Domain::A,
        index: 7,
        name: "Scene inspection and reasoning",
    },
    Workstream {
        domain: Domain::A,
        index: 8,
        name: "Rig and animation reasoning",
    },
    Workstream {
        domain: Domain::A,
        index: 9,
        name: "Preview critique and iteration",
    },
    Workstream {
        domain: Domain::A,
        index: 10,
        name: "Multi-agent coordination",
    },
    Workstream {
        domain: Domain::A,
        index: 11,
        name: "Agent memory and session continuity",
    },
    Workstream {
        domain: Domain::A,
        index: 12,
        name: "Human approval and intervention",
    },
    Workstream {
        domain: Domain::A,
        index: 13,
        name: "Agent safety and prompt-injection defense",
    },
    Workstream {
        domain: Domain::A,
        index: 14,
        name: "Agent evaluation and benchmarks",
    },
    Workstream {
        domain: Domain::A,
        index: 15,
        name: "Agent tool observability",
    },
    Workstream {
        domain: Domain::A,
        index: 16,
        name: "Autonomous QA and regression triage",
    },
    Workstream {
        domain: Domain::A,
        index: 17,
        name: "Agent-driven asset research and licensing",
    },
    Workstream {
        domain: Domain::A,
        index: 18,
        name: "Agent-driven production scheduling",
    },
    Workstream {
        domain: Domain::A,
        index: 19,
        name: "Agent handoff and documentation",
    },
    Workstream {
        domain: Domain::A,
        index: 20,
        name: "Agent marketplace and skill packaging",
    },
    Workstream {
        domain: Domain::B,
        index: 1,
        name: "Language grammar",
    },
    Workstream {
        domain: Domain::B,
        index: 2,
        name: "Type system",
    },
    Workstream {
        domain: Domain::B,
        index: 3,
        name: "Standard library",
    },
    Workstream {
        domain: Domain::B,
        index: 4,
        name: "Scene API",
    },
    Workstream {
        domain: Domain::B,
        index: 5,
        name: "Animation API",
    },
    Workstream {
        domain: Domain::B,
        index: 6,
        name: "Rigging API",
    },
    Workstream {
        domain: Domain::B,
        index: 7,
        name: "Asset API",
    },
    Workstream {
        domain: Domain::B,
        index: 8,
        name: "UI and editor API",
    },
    Workstream {
        domain: Domain::B,
        index: 9,
        name: "Reactive state",
    },
    Workstream {
        domain: Domain::B,
        index: 10,
        name: "Event system",
    },
    Workstream {
        domain: Domain::B,
        index: 11,
        name: "Deterministic scheduler",
    },
    Workstream {
        domain: Domain::B,
        index: 12,
        name: "Sandbox and capabilities",
    },
    Workstream {
        domain: Domain::B,
        index: 13,
        name: "Package manager",
    },
    Workstream {
        domain: Domain::B,
        index: 14,
        name: "Compiler optimization",
    },
    Workstream {
        domain: Domain::B,
        index: 15,
        name: "VM performance",
    },
    Workstream {
        domain: Domain::B,
        index: 16,
        name: "Debugger",
    },
    Workstream {
        domain: Domain::B,
        index: 17,
        name: "Profiler",
    },
    Workstream {
        domain: Domain::B,
        index: 18,
        name: "Language server",
    },
    Workstream {
        domain: Domain::B,
        index: 19,
        name: "Testing framework",
    },
    Workstream {
        domain: Domain::B,
        index: 20,
        name: "Language evolution and compatibility",
    },
    Workstream {
        domain: Domain::C,
        index: 1,
        name: "Scene graph",
    },
    Workstream {
        domain: Domain::C,
        index: 2,
        name: "Transform hierarchy",
    },
    Workstream {
        domain: Domain::C,
        index: 3,
        name: "Geometry and mesh",
    },
    Workstream {
        domain: Domain::C,
        index: 4,
        name: "Materials and PBR",
    },
    Workstream {
        domain: Domain::C,
        index: 5,
        name: "Textures and samplers",
    },
    Workstream {
        domain: Domain::C,
        index: 6,
        name: "Lighting",
    },
    Workstream {
        domain: Domain::C,
        index: 7,
        name: "Shadows",
    },
    Workstream {
        domain: Domain::C,
        index: 8,
        name: "Cameras",
    },
    Workstream {
        domain: Domain::C,
        index: 9,
        name: "Culling and LOD",
    },
    Workstream {
        domain: Domain::C,
        index: 10,
        name: "Instancing and batching",
    },
    Workstream {
        domain: Domain::C,
        index: 11,
        name: "Render graph",
    },
    Workstream {
        domain: Domain::C,
        index: 12,
        name: "WebGPU backend",
    },
    Workstream {
        domain: Domain::C,
        index: 13,
        name: "WebGL2 fallback",
    },
    Workstream {
        domain: Domain::C,
        index: 14,
        name: "Post-processing",
    },
    Workstream {
        domain: Domain::C,
        index: 15,
        name: "Color management",
    },
    Workstream {
        domain: Domain::C,
        index: 16,
        name: "Particles and effects",
    },
    Workstream {
        domain: Domain::C,
        index: 17,
        name: "Terrain and environment",
    },
    Workstream {
        domain: Domain::C,
        index: 18,
        name: "Text and 2D overlays",
    },
    Workstream {
        domain: Domain::C,
        index: 19,
        name: "Performance and GPU memory",
    },
    Workstream {
        domain: Domain::C,
        index: 20,
        name: "Renderer verification",
    },
    Workstream {
        domain: Domain::D,
        index: 1,
        name: "Skeleton model",
    },
    Workstream {
        domain: Domain::D,
        index: 2,
        name: "Skinning",
    },
    Workstream {
        domain: Domain::D,
        index: 3,
        name: "Rig builder and control rigs",
    },
    Workstream {
        domain: Domain::D,
        index: 4,
        name: "Auto-rigging",
    },
    Workstream {
        domain: Domain::D,
        index: 5,
        name: "IK and constraints",
    },
    Workstream {
        domain: Domain::D,
        index: 6,
        name: "Retargeting",
    },
    Workstream {
        domain: Domain::D,
        index: 7,
        name: "Facial rig",
    },
    Workstream {
        domain: Domain::D,
        index: 8,
        name: "Lip-sync and visemes",
    },
    Workstream {
        domain: Domain::D,
        index: 9,
        name: "Locomotion",
    },
    Workstream {
        domain: Domain::D,
        index: 10,
        name: "State machines",
    },
    Workstream {
        domain: Domain::D,
        index: 11,
        name: "Timeline and clips",
    },
    Workstream {
        domain: Domain::D,
        index: 12,
        name: "Curve editor",
    },
    Workstream {
        domain: Domain::D,
        index: 13,
        name: "Procedural animation",
    },
    Workstream {
        domain: Domain::D,
        index: 14,
        name: "Crowds",
    },
    Workstream {
        domain: Domain::D,
        index: 15,
        name: "Physics rigid bodies",
    },
    Workstream {
        domain: Domain::D,
        index: 16,
        name: "Cloth and hair",
    },
    Workstream {
        domain: Domain::D,
        index: 17,
        name: "Particles and destruction",
    },
    Workstream {
        domain: Domain::D,
        index: 18,
        name: "Simulation caching",
    },
    Workstream {
        domain: Domain::D,
        index: 19,
        name: "Animation compression and export",
    },
    Workstream {
        domain: Domain::D,
        index: 20,
        name: "Character validation",
    },
    Workstream {
        domain: Domain::E,
        index: 1,
        name: "Viewport",
    },
    Workstream {
        domain: Domain::E,
        index: 2,
        name: "Scene outliner",
    },
    Workstream {
        domain: Domain::E,
        index: 3,
        name: "Inspector",
    },
    Workstream {
        domain: Domain::E,
        index: 4,
        name: "Timeline",
    },
    Workstream {
        domain: Domain::E,
        index: 5,
        name: "Curve editor",
    },
    Workstream {
        domain: Domain::E,
        index: 6,
        name: "Material graph",
    },
    Workstream {
        domain: Domain::E,
        index: 7,
        name: "Rig editor",
    },
    Workstream {
        domain: Domain::E,
        index: 8,
        name: "Asset browser",
    },
    Workstream {
        domain: Domain::E,
        index: 9,
        name: "Script IDE",
    },
    Workstream {
        domain: Domain::E,
        index: 10,
        name: "Console and debugger",
    },
    Workstream {
        domain: Domain::E,
        index: 11,
        name: "Command palette",
    },
    Workstream {
        domain: Domain::E,
        index: 12,
        name: "Undo and history",
    },
    Workstream {
        domain: Domain::E,
        index: 13,
        name: "Autosave and recovery",
    },
    Workstream {
        domain: Domain::E,
        index: 14,
        name: "Workspace and layout",
    },
    Workstream {
        domain: Domain::E,
        index: 15,
        name: "Accessibility",
    },
    Workstream {
        domain: Domain::E,
        index: 16,
        name: "Localization",
    },
    Workstream {
        domain: Domain::E,
        index: 17,
        name: "Collaboration and review",
    },
    Workstream {
        domain: Domain::E,
        index: 18,
        name: "Performance and UX",
    },
    Workstream {
        domain: Domain::E,
        index: 19,
        name: "Plugin UI",
    },
    Workstream {
        domain: Domain::E,
        index: 20,
        name: "Editor testing and telemetry",
    },
    Workstream {
        domain: Domain::F,
        index: 1,
        name: "WASM core",
    },
    Workstream {
        domain: Domain::F,
        index: 2,
        name: "WebGPU runtime",
    },
    Workstream {
        domain: Domain::F,
        index: 3,
        name: "WebGL2 fallback",
    },
    Workstream {
        domain: Domain::F,
        index: 4,
        name: "JS/TS API",
    },
    Workstream {
        domain: Domain::F,
        index: 5,
        name: "Embed/player",
    },
    Workstream {
        domain: Domain::F,
        index: 6,
        name: "Browser editor",
    },
    Workstream {
        domain: Domain::F,
        index: 7,
        name: "Asset delivery",
    },
    Workstream {
        domain: Domain::F,
        index: 8,
        name: "Storage and caching",
    },
    Workstream {
        domain: Domain::F,
        index: 9,
        name: "Web workers",
    },
    Workstream {
        domain: Domain::F,
        index: 10,
        name: "Mobile performance",
    },
    Workstream {
        domain: Domain::F,
        index: 11,
        name: "Web accessibility",
    },
    Workstream {
        domain: Domain::F,
        index: 12,
        name: "Security and CSP",
    },
    Workstream {
        domain: Domain::F,
        index: 13,
        name: "Three.js migration",
    },
    Workstream {
        domain: Domain::F,
        index: 14,
        name: "React/Vue/Svelte adapters",
    },
    Workstream {
        domain: Domain::F,
        index: 15,
        name: "Real-time interaction",
    },
    Workstream {
        domain: Domain::F,
        index: 16,
        name: "XR and WebXR",
    },
    Workstream {
        domain: Domain::F,
        index: 17,
        name: "Web audio/video",
    },
    Workstream {
        domain: Domain::F,
        index: 18,
        name: "Live streaming",
    },
    Workstream {
        domain: Domain::F,
        index: 19,
        name: "Web testing and matrix",
    },
    Workstream {
        domain: Domain::F,
        index: 20,
        name: "Web deployment and observability",
    },
    Workstream {
        domain: Domain::G,
        index: 1,
        name: "Asset ingestion",
    },
    Workstream {
        domain: Domain::G,
        index: 2,
        name: "DCC interchange",
    },
    Workstream {
        domain: Domain::G,
        index: 3,
        name: "Project format",
    },
    Workstream {
        domain: Domain::G,
        index: 4,
        name: "Versioning, diff, merge",
    },
    Workstream {
        domain: Domain::G,
        index: 5,
        name: "Review and approval",
    },
    Workstream {
        domain: Domain::G,
        index: 6,
        name: "Job queue",
    },
    Workstream {
        domain: Domain::G,
        index: 7,
        name: "Worker fleet",
    },
    Workstream {
        domain: Domain::G,
        index: 8,
        name: "Distributed render",
    },
    Workstream {
        domain: Domain::G,
        index: 9,
        name: "Artifact storage",
    },
    Workstream {
        domain: Domain::G,
        index: 10,
        name: "Cost and budget",
    },
    Workstream {
        domain: Domain::G,
        index: 11,
        name: "Multi-tenant",
    },
    Workstream {
        domain: Domain::G,
        index: 12,
        name: "Secrets and sandbox",
    },
    Workstream {
        domain: Domain::G,
        index: 13,
        name: "Observability and SRE",
    },
    Workstream {
        domain: Domain::G,
        index: 14,
        name: "Backup and recovery",
    },
    Workstream {
        domain: Domain::G,
        index: 15,
        name: "Encoding and finishing",
    },
    Workstream {
        domain: Domain::G,
        index: 16,
        name: "Audio and subtitles",
    },
    Workstream {
        domain: Domain::G,
        index: 17,
        name: "Delivery and publishing",
    },
    Workstream {
        domain: Domain::G,
        index: 18,
        name: "Compliance and licensing",
    },
    Workstream {
        domain: Domain::G,
        index: 19,
        name: "Pipeline automation",
    },
    Workstream {
        domain: Domain::G,
        index: 20,
        name: "Production acceptance",
    },
    Workstream {
        domain: Domain::H,
        index: 1,
        name: "Security architecture",
    },
    Workstream {
        domain: Domain::H,
        index: 2,
        name: "Supply chain",
    },
    Workstream {
        domain: Domain::H,
        index: 3,
        name: "Release engineering",
    },
    Workstream {
        domain: Domain::H,
        index: 4,
        name: "Documentation",
    },
    Workstream {
        domain: Domain::H,
        index: 5,
        name: "Templates and examples",
    },
    Workstream {
        domain: Domain::H,
        index: 6,
        name: "Plugin SDK",
    },
    Workstream {
        domain: Domain::H,
        index: 7,
        name: "Marketplace",
    },
    Workstream {
        domain: Domain::H,
        index: 8,
        name: "Partner integrations",
    },
    Workstream {
        domain: Domain::H,
        index: 9,
        name: "Community and governance",
    },
    Workstream {
        domain: Domain::H,
        index: 10,
        name: "Support and operations",
    },
    Workstream {
        domain: Domain::H,
        index: 11,
        name: "Licensing and business model",
    },
    Workstream {
        domain: Domain::H,
        index: 12,
        name: "Benchmarking and showcases",
    },
    Workstream {
        domain: Domain::H,
        index: 13,
        name: "Compatibility matrix",
    },
    Workstream {
        domain: Domain::H,
        index: 14,
        name: "Migration services",
    },
    Workstream {
        domain: Domain::H,
        index: 15,
        name: "Training and certification",
    },
    Workstream {
        domain: Domain::H,
        index: 16,
        name: "Accessibility and localization",
    },
    Workstream {
        domain: Domain::H,
        index: 17,
        name: "Data privacy",
    },
    Workstream {
        domain: Domain::H,
        index: 18,
        name: "Incident response",
    },
    Workstream {
        domain: Domain::H,
        index: 19,
        name: "Adoption metrics",
    },
    Workstream {
        domain: Domain::H,
        index: 20,
        name: "Long-horizon research",
    },
];

pub fn workstream(domain: Domain, index: u8) -> Option<&'static Workstream> {
    if !(1..=20).contains(&index) {
        return None;
    }
    WORKSTREAMS.get((domain as usize) * 20 + usize::from(index) - 1)
}

/// The 31 dimensions this pack deepens.
pub const TARGET_DIMENSIONS: [u8; 31] = [
    1, 2, 3, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
    41, 42, 43, 44, 45, 46,
];

pub fn dimension_name(dimension: u8) -> &'static str {
    match dimension {
        1 => "User outcome and scope",
        2 => "Domain model and schema",
        3 => "Stable identity and references",
        9 => "Validation and preflight",
        10 => "Error taxonomy",
        11 => "Determinism",
        12 => "Performance budget",
        13 => "Memory budget",
        14 => "Security and capability",
        15 => "Audit and provenance",
        16 => "Observability",
        17 => "Accessibility and localization",
        18 => "Undo and recovery",
        19 => "Collaboration and diff",
        20 => "Versioning and migration",
        31 => "Native runtime surface",
        32 => "Distributed worker surface",
        33 => "Cache and streaming",
        34 => "Low-resource fallback",
        35 => "Quality tiers",
        36 => "Opt-in telemetry",
        37 => "Cost controls",
        38 => "Approval gates",
        39 => "Backup and recovery",
        40 => "Concurrency",
        41 => "Plugin and extension boundary",
        42 => "Interoperability and DCC",
        43 => "Asset pipeline",
        44 => "Data privacy",
        45 => "API compatibility",
        46 => "Deprecation",
        _ => "not a deep target dimension",
    }
}

/// Bit (dimension-1) set = cell already claimed before Phase D.
/// One mask per workstream, in `WORKSTREAMS` order.
pub const PRIOR_CLAIMED_MASKS: [u64; 160] = [
    0x000000000e707,
    0x0000000015703,
    0x0008000000707,
    0x0000000003303,
    0x0000000002f03,
    0x0000000004503,
    0x0000000040707,
    0x0000000000703,
    0x0001000008d03,
    0x000800004d403,
    0x0000100021703,
    0x000a000062703,
    0x008000000f703,
    0x0000000008403,
    0x000000000cc03,
    0x0000000008503,
    0x0040000006103,
    0x0009000000d03,
    0x0000000000403,
    0x0010000082307,
    0x0000000000203,
    0x0000000000306,
    0x0000000000402,
    0x0000000000104,
    0x0000000000402,
    0x0000000000102,
    0x0040000002104,
    0x0012000002000,
    0x0000000040402,
    0x0000000004402,
    0x0000000000c02,
    0x0001000003900,
    0x0040000086004,
    0x0000000000c00,
    0x0000000008800,
    0x0000000008000,
    0x0000000008800,
    0x0000000010200,
    0x0000000000000,
    0x0300000080000,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000000001f02,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000100001f02,
    0x0000000000f02,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000000000702,
    0x0000600000f02,
    0x0000000000702,
    0x0000000000f02,
    0x0000700009f02,
    0x0000000000702,
    0x0000000081707,
    0x0000000001f03,
    0x0000000000707,
    0x0000000008503,
    0x0000000000d03,
    0x0020000008507,
    0x0000000000703,
    0x0000000010403,
    0x0000000008403,
    0x0000000008707,
    0x0000000020703,
    0x0000000000703,
    0x0000000002403,
    0x0000600001c03,
    0x0000000001c03,
    0x0000400000c03,
    0x0000000001c03,
    0x0000100021707,
    0x0000000008c03,
    0x0000000008703,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000031502,
    0x0000000081a02,
    0x0000600000002,
    0x0000200000000,
    0x0300000000100,
    0x0000000010002,
    0x0000000060000,
    0x0040100000300,
    0x0084100081000,
    0x0008080000800,
    0x0000600001800,
    0x0000000010000,
    0x0002000002000,
    0x0020000000000,
    0x0108000020000,
    0x0000000000800,
    0x0000400000002,
    0x0000000010100,
    0x0001000002000,
    0x0000000000400,
    0x0080900008200,
    0x0040100025706,
    0x0020000084702,
    0x01000000a4306,
    0x000c0000e4706,
    0x008200004c306,
    0x000808002c706,
    0x000028000bb02,
    0x000c08002c706,
    0x0084100025706,
    0x0003000008302,
    0x0080000006302,
    0x0080000006302,
    0x000000000c202,
    0x0004000024106,
    0x0007480004f06,
    0x0000000014702,
    0x0003000014506,
    0x00c2000006102,
    0x0102000004302,
    0x0000000004102,
    0x0082000006302,
    0x0000000084102,
    0x0200000080302,
    0x0200000010001,
    0x0000000000000,
    0x03fff400fff07,
    0x03fef400fff07,
    0x0110000080303,
    0x0002000004302,
    0x0081000008302,
    0x0043000002303,
    0x0000000008702,
    0x0300000080102,
    0x0000000020102,
    0x0000000000102,
    0x0000000010000,
    0x0080800026303,
    0x000000000c302,
    0x0080800008103,
    0x0001000000103,
];

pub fn prior_claimed(ws: &Workstream, dimension: u8) -> bool {
    if !(1..=50).contains(&dimension) {
        return false;
    }
    PRIOR_CLAIMED_MASKS[ws.ordinal()] & (1u64 << (dimension - 1)) != 0
}

/// Cells this pack must never claim: plugin-map N/B verdicts.
pub fn excluded(ws: &Workstream, dimension: u8) -> bool {
    ws.domain == Domain::H
        && ((ws.index == 6 && dimension == 32)
            || (ws.index == 7 && (dimension == 32 || dimension == 37)))
}

pub fn deep_claimed(ws: &Workstream, dimension: u8) -> bool {
    TARGET_DIMENSIONS.contains(&dimension)
        && !prior_claimed(ws, dimension)
        && !excluded(ws, dimension)
}

/// Every deep-claimed (workstream, dimension) pair, sorted.
pub fn deep_claimed_cells() -> Vec<(&'static Workstream, u8)> {
    let mut out = Vec::new();
    for ws in WORKSTREAMS.iter() {
        for dim in TARGET_DIMENSIONS {
            if deep_claimed(ws, dim) {
                out.push((ws, dim));
            }
        }
    }
    out
}

/// Per-domain budgets and policy ceilings. Values are decision
/// models (ceilings a host enforces), never measured numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainProfile {
    pub perf_budget_us: u64,
    pub memory_budget_bytes: u64,
    pub cost_cap_cents: u64,
    pub cache_budget_bytes: u64,
    pub max_concurrency: u32,
    pub retention_days: u32,
    /// Highest capability tier (0 read, 1 write, 2 export,
    /// 3 destructive) usable without an approval gate.
    pub unapproved_capability: u8,
    /// Minimum WCAG contrast ratio x100 for text surfaces.
    pub min_contrast_x100: u32,
}

pub fn domain_profile(domain: Domain) -> DomainProfile {
    match domain {
        // Agent turns are latency-tolerant but cost-capped hard.
        Domain::A => DomainProfile {
            perf_budget_us: 2_000_000,
            memory_budget_bytes: 256 << 20,
            cost_cap_cents: 500,
            cache_budget_bytes: 64 << 20,
            max_concurrency: 8,
            retention_days: 90,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Script VM: tight per-frame budget, small memory.
        Domain::B => DomainProfile {
            perf_budget_us: 4_000,
            memory_budget_bytes: 128 << 20,
            cost_cap_cents: 100,
            cache_budget_bytes: 32 << 20,
            max_concurrency: 4,
            retention_days: 365,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Rendering: frame budget, large GPU-side memory ceiling.
        Domain::C => DomainProfile {
            perf_budget_us: 16_667,
            memory_budget_bytes: 2 << 30,
            cost_cap_cents: 2_000,
            cache_budget_bytes: 1 << 30,
            max_concurrency: 16,
            retention_days: 365,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Rig/sim: solver budget, bounded caches.
        Domain::D => DomainProfile {
            perf_budget_us: 8_333,
            memory_budget_bytes: 1 << 30,
            cost_cap_cents: 1_000,
            cache_budget_bytes: 512 << 20,
            max_concurrency: 8,
            retention_days: 365,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Editor: interaction budget, strictest contrast floor.
        Domain::E => DomainProfile {
            perf_budget_us: 16_667,
            memory_budget_bytes: 512 << 20,
            cost_cap_cents: 200,
            cache_budget_bytes: 256 << 20,
            max_concurrency: 2,
            retention_days: 180,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Web/mobile: smallest memory and cache ceilings.
        Domain::F => DomainProfile {
            perf_budget_us: 16_667,
            memory_budget_bytes: 256 << 20,
            cost_cap_cents: 300,
            cache_budget_bytes: 128 << 20,
            max_concurrency: 4,
            retention_days: 90,
            unapproved_capability: 0,
            min_contrast_x100: 450,
        },
        // Production/cloud: job-scale budgets, cost is the gate.
        Domain::G => DomainProfile {
            perf_budget_us: 60_000_000,
            memory_budget_bytes: 4 << 30,
            cost_cap_cents: 10_000,
            cache_budget_bytes: 2 << 30,
            max_concurrency: 64,
            retention_days: 730,
            unapproved_capability: 1,
            min_contrast_x100: 450,
        },
        // Trust/ecosystem: read-mostly, longest retention.
        Domain::H => DomainProfile {
            perf_budget_us: 1_000_000,
            memory_budget_bytes: 256 << 20,
            cost_cap_cents: 500,
            cache_budget_bytes: 64 << 20,
            max_concurrency: 4,
            retention_days: 2555,
            unapproved_capability: 0,
            min_contrast_x100: 450,
        },
    }
}

/// Workstream-scaled profile: later workstreams in a domain
/// (acceptance/research ends) get tighter cost, earlier ones
/// (core model ends) get tighter perf. Deterministic.
pub fn profile_for(ws: &Workstream) -> DomainProfile {
    let mut p = domain_profile(ws.domain);
    let idx = u64::from(ws.index);
    p.cost_cap_cents = p.cost_cap_cents.saturating_mul(21 - idx) / 20;
    p.perf_budget_us = p.perf_budget_us.saturating_mul(10 + idx) / 20;
    p
}

/// A generic record a domain validator judges: string fields
/// plus integer metrics. Hosts map their real model onto it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepRecord {
    pub fields: BTreeMap<String, String>,
    pub metrics: BTreeMap<String, i64>,
}

impl DeepRecord {
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }
    pub fn metric(&self, key: &str) -> Option<i64> {
        self.metrics.get(key).copied()
    }
}

/// Verdict of one dimension engine for one workstream cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepVerdict {
    pub workstream: String,
    pub dimension: u8,
    pub cell: u32,
    pub ok: bool,
    /// Stable issue codes, sorted, empty iff `ok`.
    pub issues: Vec<String>,
}

pub fn verdict(ws: &Workstream, dimension: u8, mut issues: Vec<String>) -> DeepVerdict {
    issues.sort();
    issues.dedup();
    DeepVerdict {
        workstream: ws.code(),
        dimension,
        cell: ws.cell(dimension),
        ok: issues.is_empty(),
        issues,
    }
}

fn require(rec: &DeepRecord, key: &str, issues: &mut Vec<String>) {
    match rec.field(key) {
        Some(v) if !v.trim().is_empty() => {}
        _ => issues.push(format!("missing_field:{key}")),
    }
}

fn metric_at_most(rec: &DeepRecord, key: &str, max: i64, issues: &mut Vec<String>) {
    match rec.metric(key) {
        Some(v) if v >= 0 && v <= max => {}
        Some(_) => issues.push(format!("metric_out_of_range:{key}")),
        None => issues.push(format!("missing_metric:{key}")),
    }
}

fn metric_at_least(rec: &DeepRecord, key: &str, min: i64, issues: &mut Vec<String>) {
    match rec.metric(key) {
        Some(v) if v >= min => {}
        Some(_) => issues.push(format!("metric_out_of_range:{key}")),
        None => issues.push(format!("missing_metric:{key}")),
    }
}

/// Domain-specific validators: each domain demands different
/// fields and bounds, on top of the generic dimension engines.
/// Returns sorted issue codes; empty = record is domain-valid.
pub fn validate_domain_record(ws: &Workstream, rec: &DeepRecord) -> Vec<String> {
    let p = profile_for(ws);
    let mut issues = Vec::new();
    match ws.domain {
        Domain::A => {
            require(rec, "actor", &mut issues);
            require(rec, "intent", &mut issues);
            require(rec, "approval_class", &mut issues);
            metric_at_most(rec, "autonomy_level", 3, &mut issues);
            if rec.field("approval_class") == Some("none")
                && rec.metric("autonomy_level").unwrap_or(0) > 1
            {
                issues.push("autonomy_without_approval".to_string());
            }
        }
        Domain::B => {
            require(rec, "source_hash", &mut issues);
            require(rec, "capability_set", &mut issues);
            metric_at_most(rec, "instruction_budget", 10_000_000, &mut issues);
            let caps = rec.field("capability_set").unwrap_or("");
            if caps.split(',').any(|c| c == "network" || c == "process") {
                issues.push("forbidden_capability".to_string());
            }
        }
        Domain::C => {
            require(rec, "color_space", &mut issues);
            require(rec, "quality_tier", &mut issues);
            metric_at_most(rec, "triangles", 50_000_000, &mut issues);
            metric_at_most(
                rec,
                "gpu_bytes",
                i64::try_from(p.memory_budget_bytes).unwrap_or(i64::MAX),
                &mut issues,
            );
        }
        Domain::D => {
            require(rec, "rig_id", &mut issues);
            metric_at_most(rec, "bone_count", 1024, &mut issues);
            metric_at_most(rec, "max_influences", 4, &mut issues);
            metric_at_most(rec, "sim_steps", 100_000, &mut issues);
        }
        Domain::E => {
            require(rec, "panel_id", &mut issues);
            require(rec, "focus_label", &mut issues);
            metric_at_least(
                rec,
                "contrast_x100",
                i64::from(p.min_contrast_x100),
                &mut issues,
            );
            metric_at_most(rec, "tab_stops", 200, &mut issues);
        }
        Domain::F => {
            require(rec, "tier", &mut issues);
            require(rec, "fallback", &mut issues);
            metric_at_most(rec, "wasm_bytes", 16 << 20, &mut issues);
            if rec.field("tier") == Some("webgpu") && rec.field("fallback") == Some("none") {
                issues.push("webgpu_without_fallback".to_string());
            }
        }
        Domain::G => {
            require(rec, "job_id", &mut issues);
            require(rec, "artifact_hash", &mut issues);
            metric_at_most(
                rec,
                "cost_cents",
                i64::try_from(p.cost_cap_cents).unwrap_or(i64::MAX),
                &mut issues,
            );
            metric_at_most(rec, "retries", 5, &mut issues);
        }
        Domain::H => {
            require(rec, "policy_id", &mut issues);
            require(rec, "license", &mut issues);
            metric_at_most(
                rec,
                "retention_days",
                i64::from(p.retention_days),
                &mut issues,
            );
            if rec.field("license") == Some("unknown") {
                issues.push("unknown_license".to_string());
            }
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// A canonical domain-valid record, used by conformance tests
/// and as a host mapping example.
pub fn canonical_record(ws: &Workstream) -> DeepRecord {
    let mut rec = DeepRecord::default();
    fn f(rec: &mut DeepRecord, k: &str, v: &str) {
        rec.fields.insert(k.to_string(), v.to_string());
    }
    fn m(rec: &mut DeepRecord, k: &str, v: i64) {
        rec.metrics.insert(k.to_string(), v);
    }
    match ws.domain {
        Domain::A => {
            f(&mut rec, "actor", "agent");
            f(&mut rec, "intent", "render preview");
            f(&mut rec, "approval_class", "expensive");
            m(&mut rec, "autonomy_level", 2);
        }
        Domain::B => {
            f(&mut rec, "source_hash", "abc123");
            f(&mut rec, "capability_set", "scene,asset");
            m(&mut rec, "instruction_budget", 100_000);
        }
        Domain::C => {
            f(&mut rec, "color_space", "srgb");
            f(&mut rec, "quality_tier", "review");
            m(&mut rec, "triangles", 100_000);
            m(&mut rec, "gpu_bytes", 64 << 20);
        }
        Domain::D => {
            f(&mut rec, "rig_id", "rig-1");
            m(&mut rec, "bone_count", 64);
            m(&mut rec, "max_influences", 4);
            m(&mut rec, "sim_steps", 240);
        }
        Domain::E => {
            f(&mut rec, "panel_id", "inspector");
            f(&mut rec, "focus_label", "Inspector");
            m(&mut rec, "contrast_x100", 700);
            m(&mut rec, "tab_stops", 24);
        }
        Domain::F => {
            f(&mut rec, "tier", "webgpu");
            f(&mut rec, "fallback", "webgl2");
            m(&mut rec, "wasm_bytes", 4 << 20);
        }
        Domain::G => {
            f(&mut rec, "job_id", "job-1");
            f(&mut rec, "artifact_hash", "def456");
            m(&mut rec, "cost_cents", 10);
            m(&mut rec, "retries", 1);
        }
        Domain::H => {
            f(&mut rec, "policy_id", "pol-1");
            f(&mut rec, "license", "MIT");
            m(&mut rec, "retention_days", 365);
        }
    }
    rec
}

/// Deterministic FNV-1a 64 hash, shared by the engines.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_shape_and_cells() {
        assert_eq!(WORKSTREAMS.len(), 160);
        assert_eq!(workstream(Domain::A, 1).unwrap().cell(1), 2001);
        assert_eq!(workstream(Domain::H, 20).unwrap().cell(50), 10000);
        assert_eq!(workstream(Domain::A, 12).unwrap().cell(38), 2588);
        assert!(workstream(Domain::A, 0).is_none());
        assert!(workstream(Domain::A, 21).is_none());
        for ws in WORKSTREAMS.iter() {
            assert!(!ws.name.is_empty());
            assert_eq!(WORKSTREAMS[ws.ordinal()].code(), ws.code());
        }
    }

    #[test]
    fn prior_claim_exclusion_counts() {
        let prior: usize = WORKSTREAMS
            .iter()
            .map(|ws| {
                TARGET_DIMENSIONS
                    .iter()
                    .filter(|d| prior_claimed(ws, **d))
                    .count()
            })
            .sum();
        assert_eq!(prior, 872);
        assert_eq!(deep_claimed_cells().len(), 4085);
        // Spot checks against the source maps.
        let a01 = workstream(Domain::A, 1).unwrap();
        assert!(prior_claimed(a01, 1) && !deep_claimed(a01, 1));
        assert!(deep_claimed(a01, 31));
        let h07 = workstream(Domain::H, 7).unwrap();
        assert!(!deep_claimed(h07, 32) && !deep_claimed(h07, 37));
    }

    #[test]
    fn canonical_records_pass_domain_validators() {
        for ws in WORKSTREAMS.iter() {
            let issues = validate_domain_record(ws, &canonical_record(ws));
            assert!(issues.is_empty(), "{}: {issues:?}", ws.code());
            let empty = validate_domain_record(ws, &DeepRecord::default());
            assert!(!empty.is_empty(), "{} empty record must fail", ws.code());
        }
    }

    #[test]
    fn domain_validators_differ() {
        // A webgpu record without fallback fails F rules but the
        // same shape is not judged by them in domain A.
        let f02 = workstream(Domain::F, 2).unwrap();
        let mut rec = canonical_record(f02);
        rec.fields.insert("fallback".into(), "none".into());
        assert!(validate_domain_record(f02, &rec).contains(&"webgpu_without_fallback".to_string()));
        let b12 = workstream(Domain::B, 12).unwrap();
        let mut rec = canonical_record(b12);
        rec.fields
            .insert("capability_set".into(), "scene,network".into());
        assert!(validate_domain_record(b12, &rec).contains(&"forbidden_capability".to_string()));
    }
}
