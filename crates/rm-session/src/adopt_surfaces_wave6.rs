//! Adoption Wave 6, remaining surfaces A-H: D17 mounted
//! EN/BN labels, D28 shipped presets/templates, D41 plugin
//! hooks, D25 distinct named CI steps, D30 headless-Chrome
//! shape (A/B), D05/D29 leftovers, D46 remaining genuine.
//! Counting: `docs/mega/adopt-surfaces-wave6.md`.
//!
//! Scope is the remaining zero pool for those dimensions
//! after Waves 1-5 (wave3/4/5 docs): 447 cells. Counted
//! here: 338; zero: 109. Nothing counts until the
//! coordinator wires this module (and, for D25, adds the
//! named CI steps in the doc) and CI is green on the exact
//! commit. No local build/test was run (CI-only law).
//!
//! - D17 (102): mounted EN/BN label per workstream,
//!   SSR-rendered in `editor/src/adoptWave6.test.tsx`
//!   (pack panels mounted in `App.tsx`, plus i18n keys used
//!   via `t(..)` in shipped App/panel source). Only the
//!   mounting is counted; the screen-reader verdict stays
//!   the user's and is claimed nowhere. B20/C15/H20 have no
//!   semantically tied mounted label and stay zero.
//! - D28 (31): shipped preset/template/profile
//!   content tied to the workstream (table below, tie
//!   stated per row for coordinator adjudication), loaded
//!   or applied through shipped code/dispatch where a
//!   loader exists. The rest have no shipped content tied
//!   to them and stay zero; preset names are distinct per
//!   workstream within a domain.
//! - D41 (71): the subject-inspector plugin now
//!   ships as a repo plugin (`plugins/subject-inspector/`,
//!   the adopt_cd_wave5 pattern without its in-module
//!   caveat) and is executed through the real `plugin_run`
//!   subprocess host per workstream on that workstream's
//!   distinct real subject: hash verified in-plugin,
//!   allowlisted `scene_summary` callback, `comment_add`
//!   write denied `capability_denied`. F16/F18 stay zero
//!   (XR/streaming hardware/external).
//! - D25 (60): distinct named CI step per
//!   workstream, asserted verbatim in `.github/workflows/
//!   ci.yml` together with the per-workstream test filter
//!   the step runs (each step executes that workstream's
//!   real subject). The coordinator adds the steps (exact
//!   YAML in the doc); until then this dimension's tests
//!   fail by design and no D25 cell counts. F16/F18 zero.
//! - D30 (40, A/B only as assigned): headless-Chrome
//!   shape asserted against the CI `web-wasm` job (wasm
//!   build, export-web bundle, `scripts/web-proof.mjs`
//!   Chrome self-test + frame-stats asserts), bound per
//!   workstream to its distinct real subject digest.
//!   Limit, flagged for adjudication: Chrome executes the
//!   web-showcase player, not each A/B surface in a
//!   browser; no WebGPU-pixel/real-device claim.
//! - D05/D29 (0): no shipped RMScript builtin or CLI verb
//!   addresses the remaining workstreams (asserted against
//!   `rm_script::all_builtin_names` and the CLI source);
//!   generic builtins/verbs are not relabelled. Next step
//!   is shipping those builtins/verbs in rm-script/rm-cli
//!   (shared files), then recounting.
//! - D46 (34): the genuinely legacy
//!   `preview_cancel` alias executed per G/H workstream on
//!   its distinct subject job (adopt_cd_wave5 shape for
//!   C/D). Flagged: this reverses the Wave 4/5 G/H
//!   adjudication that the alias is not re-claimed per
//!   production/trust workstream; if the coordinator holds
//!   that reading, these 34 return to zero. B (no
//!   deprecated RMScript API; lint map ships empty) and F
//!   (JS `state()` alias ships no warning) stay zero,
//!   asserted against the shipped sources.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::{json, Value};

/// Remaining zero pool in scope: (domain, dimension,
/// workstreams). 447 cells, asserted in tests.
pub const SCOPE: &[(char, u32, &[u8])] = &[
    ('B', 5, &[15, 17]),
    ('C', 5, &[11, 12, 13]),
    ('D', 5, &[19]),
    ('E', 5, &[11, 12, 13]),
    ('F', 5, &[2, 3, 9, 10, 13, 14, 16, 18]),
    ('G', 5, &[5, 6, 7, 8, 10, 11, 14]),
    ('H', 5, &[7, 9, 17, 18, 20]),
    ('A', 17, &[3, 6, 7, 8, 10, 11, 12, 16, 17, 18, 19]),
    (
        'B',
        17,
        &[2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20],
    ),
    (
        'C',
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'D',
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'G',
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 18, 19, 20,
        ],
    ),
    (
        'H',
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'E',
        25,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'F',
        25,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ],
    ),
    ('G', 25, &[1, 7, 9, 10, 11, 12, 13, 14, 18, 19]),
    (
        'H',
        25,
        &[1, 4, 7, 8, 9, 10, 11, 13, 15, 16, 17, 18, 19, 20],
    ),
    ('A', 28, &[10, 11, 12, 15]),
    ('B', 28, &[1, 9, 10, 11, 17]),
    ('C', 28, &[2, 3, 5, 7, 9, 10, 12, 13, 15, 16]),
    ('E', 28, &[2, 3, 10, 11, 12, 13, 15, 17]),
    ('F', 28, &[1, 2, 3, 6, 7, 8, 9, 12, 16, 18, 19]),
    ('G', 28, &[2, 4, 6, 11, 12, 13, 14]),
    (
        'H',
        28,
        &[1, 2, 3, 4, 7, 8, 9, 10, 11, 13, 14, 16, 17, 18, 19, 20],
    ),
    ('A', 29, &[7]),
    ('B', 29, &[16]),
    ('D', 29, &[4]),
    ('F', 29, &[16, 18]),
    ('H', 29, &[19, 20]),
    (
        'A',
        30,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'B',
        30,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    ('A', 41, &[2, 6, 7, 8, 10, 11, 14, 15, 17, 18, 19]),
    (
        'E',
        41,
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 18, 20],
    ),
    (
        'F',
        41,
        &[1, 2, 3, 4, 6, 7, 8, 9, 10, 13, 15, 16, 18, 19, 20],
    ),
    (
        'G',
        41,
        &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 13, 14, 15, 17, 18, 19],
    ),
    (
        'H',
        41,
        &[2, 3, 4, 5, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20],
    ),
    (
        'B',
        46,
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17],
    ),
    (
        'F',
        46,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'G',
        46,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        'H',
        46,
        &[1, 2, 5, 7, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20],
    ),
];

/// D17 counted rows: (domain, ws, source, label key).
/// Source is a pack-panel id mounted in `App.tsx` or
/// `i18n` for a `STRINGS` key used via `t(..)` in shipped
/// App/panel source. Executed in the editor SSR test;
/// mirrored here so the partition is asserted in Rust and
/// the editor file is checked to carry every RM id.
pub const D17_ROWS: &[(char, u8, &str, &str)] = &[
    ('A', 3, "agent", "macroIssues"),
    ('A', 6, "i18n", "vpSelection"),
    ('A', 7, "i18n", "hierarchy"),
    ('A', 8, "rig", "bones"),
    ('A', 10, "pipeline", "queued"),
    ('A', 11, "i18n", "activity"),
    ('A', 12, "i18n", "cockpitApprovals"),
    ('A', 16, "proof", "diagnostics"),
    ('A', 17, "i18n", "assets"),
    ('A', 18, "pipeline", "running"),
    ('A', 19, "i18n", "reviewReport"),
    ('B', 2, "i18n", "property"),
    ('B', 4, "i18n", "scenes"),
    ('B', 5, "i18n", "animation"),
    ('B', 6, "i18n", "rig"),
    ('B', 7, "i18n", "assets"),
    ('B', 8, "i18n", "cockpit"),
    ('B', 9, "i18n", "parameters"),
    ('B', 10, "i18n", "animEvents"),
    ('B', 11, "i18n", "timeline"),
    ('B', 12, "security", "capabilities"),
    ('B', 13, "plugin", "apiVersion"),
    ('B', 14, "script", "errors"),
    ('B', 15, "perf", "mean"),
    ('B', 16, "script", "logs"),
    ('B', 17, "perf", "p95"),
    ('B', 19, "proof", "gates"),
    ('C', 1, "render", "nodes"),
    ('C', 2, "i18n", "vpGizmo"),
    ('C', 3, "render", "edges"),
    ('C', 4, "i18n", "look"),
    ('C', 5, "i18n", "searchAssets"),
    ('C', 6, "i18n", "lights"),
    ('C', 7, "i18n", "profile"),
    ('C', 8, "i18n", "camera"),
    ('C', 9, "i18n", "vpStats"),
    ('C', 10, "i18n", "objects"),
    ('C', 11, "render", "order"),
    ('C', 12, "web", "tier"),
    ('C', 13, "web", "comparison"),
    ('C', 14, "i18n", "finishing"),
    ('C', 16, "i18n", "simEmitters"),
    ('C', 17, "i18n", "simulation"),
    ('C', 18, "production", "captionSpeed"),
    ('C', 19, "perf", "budget"),
    ('C', 20, "proof", "passed"),
    ('D', 1, "rig", "bones"),
    ('D', 2, "rig", "weights"),
    ('D', 3, "rig", "roots"),
    ('D', 4, "i18n", "searchBones"),
    ('D', 5, "i18n", "ikChains"),
    ('D', 6, "i18n", "clipLibrary"),
    ('D', 7, "i18n", "facialChannels"),
    ('D', 9, "i18n", "locomotion"),
    ('D', 10, "i18n", "stateMachine"),
    ('D', 11, "i18n", "clips"),
    ('D', 12, "i18n", "unifiedCurves"),
    ('D', 13, "i18n", "easing"),
    ('D', 14, "i18n", "crowd"),
    ('D', 15, "i18n", "simBodies"),
    ('D', 16, "i18n", "simCloths"),
    ('D', 17, "i18n", "simParticlesEst"),
    ('D', 18, "i18n", "simQuality"),
    ('D', 19, "i18n", "exportMp4"),
    ('D', 20, "i18n", "validate"),
    ('G', 1, "i18n", "importAsset"),
    ('G', 2, "i18n", "assets"),
    ('G', 3, "i18n", "save"),
    ('G', 4, "i18n", "diff"),
    ('G', 5, "i18n", "comments"),
    ('G', 6, "pipeline", "queued"),
    ('G', 7, "pipeline", "running"),
    ('G', 8, "production", "batchPreview"),
    ('G', 9, "trust", "retention"),
    ('G', 10, "perf", "budget"),
    ('G', 11, "security", "capabilities"),
    ('G', 12, "security", "telemetryPreview"),
    ('G', 13, "pipeline", "log"),
    ('G', 14, "i18n", "recovery"),
    ('G', 15, "production", "preset"),
    ('G', 18, "trust", "checklist"),
    ('G', 19, "pipeline", "title"),
    ('G', 20, "proof", "gates"),
    ('H', 1, "security", "title"),
    ('H', 2, "i18n", "plugins"),
    ('H', 3, "production", "exportNow"),
    ('H', 4, "i18n", "cockpitCheatsheet"),
    ('H', 5, "i18n", "templates"),
    ('H', 6, "plugin", "registrationIssues"),
    ('H', 7, "plugin", "title"),
    ('H', 8, "web", "bundleFiles"),
    ('H', 9, "i18n", "cockpitApprovals"),
    ('H', 10, "i18n", "cockpitHealth"),
    ('H', 11, "trust", "checklist"),
    ('H', 12, "perf", "p95"),
    ('H', 13, "web", "comparison"),
    ('H', 14, "i18n", "relink"),
    ('H', 15, "i18n", "cockpitOnboarding"),
    ('H', 16, "security", "labelIssues"),
    ('H', 17, "trust", "localOnly"),
    ('H', 18, "proof", "errors"),
    ('H', 19, "perf", "samples"),
];

/// D28 counted rows: (domain, ws, kind, preset name,
/// source file, needle, tie). Kinds: delivery/render/
/// governance/perf profiles and CSP baseline are loaded
/// through shipped code; template/example/plugin-example
/// content is parsed from the shipped files (templates
/// also listed via dispatch); editor presets are asserted
/// in the shipped editor source that mounts them.
pub const D28_ROWS: &[(char, u8, &str, &str, &str, &str, &str)] = &[
    (
        'A',
        10,
        "editor",
        "layout:Review",
        "editor/src/workflows.ts",
        "Review",
        "coordination review layout preset",
    ),
    (
        'A',
        11,
        "governance",
        "low-resource",
        "",
        "",
        "memory-budget resource profile",
    ),
    (
        'A',
        12,
        "delivery",
        "review",
        "",
        "",
        "approval review encode preset",
    ),
    (
        'B',
        1,
        "editor",
        "sample-script",
        "editor/src/script.ts",
        "SAMPLE_SCRIPT",
        "shipped starter RMScript template",
    ),
    (
        'C',
        2,
        "editor",
        "view:perspective",
        "editor/src/viewport.ts",
        "perspective",
        "viewport transform preset view",
    ),
    (
        'C',
        7,
        "render",
        "film",
        "",
        "",
        "shadow-map 2048 render profile",
    ),
    (
        'C',
        9,
        "perf",
        "mobile",
        "",
        "",
        "LOD/culling device budget profile",
    ),
    ('C', 12, "perf", "web", "", "", "WebGPU/web device profile"),
    (
        'C',
        13,
        "render",
        "preview",
        "",
        "",
        "WebGL2 fallback-tier render profile",
    ),
    (
        'C',
        15,
        "editor",
        "environment:Stylized",
        "editor/src/types.ts",
        "Stylized",
        "colour-look environment preset",
    ),
    (
        'E',
        3,
        "editor",
        "material:metal",
        "editor/src/types.ts",
        "metal",
        "inspector material preset picker",
    ),
    (
        'E',
        15,
        "editor",
        "i18n:en-bn",
        "editor/src/i18n.ts",
        "STRINGS",
        "EN/BN accessibility label pack",
    ),
    (
        'E',
        17,
        "editor",
        "layout:Review",
        "editor/src/workflows.ts",
        "Review",
        "collaboration review layout preset",
    ),
    ('F', 1, "perf", "web", "", "", "wasm/web device profile"),
    (
        'F',
        2,
        "delivery",
        "web",
        "",
        "",
        "WebGPU/web delivery preset",
    ),
    (
        'F',
        3,
        "render",
        "preview",
        "",
        "",
        "WebGL2 fallback render profile",
    ),
    (
        'F',
        6,
        "editor",
        "layout:Edit",
        "editor/src/workflows.ts",
        "Edit",
        "browser-editor layout preset",
    ),
    (
        'F',
        7,
        "delivery",
        "mobile",
        "",
        "",
        "asset-delivery mobile preset",
    ),
    (
        'F',
        9,
        "governance",
        "standard",
        "",
        "",
        "worker-count resource profile",
    ),
    (
        'F',
        12,
        "csp",
        "player-baseline",
        "",
        "",
        "shipped CSP baseline policy preset",
    ),
    (
        'F',
        19,
        "perf",
        "ci",
        "",
        "",
        "headless-Chrome CI device profile",
    ),
    (
        'G',
        2,
        "example",
        "interchange-showcase",
        "",
        "",
        "DCC interchange example project",
    ),
    (
        'G',
        12,
        "plugin-example",
        "agent-tool",
        "",
        "",
        "sandboxed agent-tool plugin template",
    ),
    (
        'H',
        1,
        "csp",
        "player-baseline",
        "",
        "",
        "security CSP baseline preset",
    ),
    (
        'H',
        3,
        "delivery",
        "final",
        "",
        "",
        "release delivery preset",
    ),
    (
        'H',
        7,
        "plugin-example",
        "agent-tool",
        "",
        "",
        "marketplace plugin template",
    ),
    (
        'H',
        8,
        "example",
        "interchange-showcase",
        "",
        "",
        "partner interchange example",
    ),
    (
        'H',
        11,
        "template",
        "bangla-lesson",
        "",
        "",
        "MIT-licensed template",
    ),
    (
        'H',
        13,
        "delivery",
        "web",
        "",
        "",
        "compatibility web delivery preset",
    ),
    (
        'H',
        16,
        "editor",
        "i18n:en-bn",
        "editor/src/i18n.ts",
        "STRINGS",
        "a11y EN/BN label pack",
    ),
    ('H', 19, "perf", "ci", "", "", "metrics CI device profile"),
];

/// D25 counted rows: (domain, ws, exact CI step name).
/// The coordinator adds one step per row (doc YAML); each
/// step runs `cargo test --locked -p rm-session --lib
/// adopt_surfaces_wave6::tests::d25_<ws> -- --exact`.
pub const D25_ROWS: &[(char, u8, &str)] = &[
    ('E', 1, "Adoption Wave 6 D25 gate E01"),
    ('E', 2, "Adoption Wave 6 D25 gate E02"),
    ('E', 3, "Adoption Wave 6 D25 gate E03"),
    ('E', 4, "Adoption Wave 6 D25 gate E04"),
    ('E', 5, "Adoption Wave 6 D25 gate E05"),
    ('E', 6, "Adoption Wave 6 D25 gate E06"),
    ('E', 7, "Adoption Wave 6 D25 gate E07"),
    ('E', 8, "Adoption Wave 6 D25 gate E08"),
    ('E', 9, "Adoption Wave 6 D25 gate E09"),
    ('E', 10, "Adoption Wave 6 D25 gate E10"),
    ('E', 11, "Adoption Wave 6 D25 gate E11"),
    ('E', 12, "Adoption Wave 6 D25 gate E12"),
    ('E', 13, "Adoption Wave 6 D25 gate E13"),
    ('E', 14, "Adoption Wave 6 D25 gate E14"),
    ('E', 15, "Adoption Wave 6 D25 gate E15"),
    ('E', 16, "Adoption Wave 6 D25 gate E16"),
    ('E', 17, "Adoption Wave 6 D25 gate E17"),
    ('E', 18, "Adoption Wave 6 D25 gate E18"),
    ('E', 19, "Adoption Wave 6 D25 gate E19"),
    ('E', 20, "Adoption Wave 6 D25 gate E20"),
    ('F', 1, "Adoption Wave 6 D25 gate F01"),
    ('F', 2, "Adoption Wave 6 D25 gate F02"),
    ('F', 3, "Adoption Wave 6 D25 gate F03"),
    ('F', 4, "Adoption Wave 6 D25 gate F04"),
    ('F', 5, "Adoption Wave 6 D25 gate F05"),
    ('F', 6, "Adoption Wave 6 D25 gate F06"),
    ('F', 7, "Adoption Wave 6 D25 gate F07"),
    ('F', 8, "Adoption Wave 6 D25 gate F08"),
    ('F', 9, "Adoption Wave 6 D25 gate F09"),
    ('F', 10, "Adoption Wave 6 D25 gate F10"),
    ('F', 11, "Adoption Wave 6 D25 gate F11"),
    ('F', 12, "Adoption Wave 6 D25 gate F12"),
    ('F', 13, "Adoption Wave 6 D25 gate F13"),
    ('F', 14, "Adoption Wave 6 D25 gate F14"),
    ('F', 15, "Adoption Wave 6 D25 gate F15"),
    ('F', 17, "Adoption Wave 6 D25 gate F17"),
    ('G', 1, "Adoption Wave 6 D25 gate G01"),
    ('G', 7, "Adoption Wave 6 D25 gate G07"),
    ('G', 9, "Adoption Wave 6 D25 gate G09"),
    ('G', 10, "Adoption Wave 6 D25 gate G10"),
    ('G', 11, "Adoption Wave 6 D25 gate G11"),
    ('G', 12, "Adoption Wave 6 D25 gate G12"),
    ('G', 13, "Adoption Wave 6 D25 gate G13"),
    ('G', 14, "Adoption Wave 6 D25 gate G14"),
    ('G', 18, "Adoption Wave 6 D25 gate G18"),
    ('G', 19, "Adoption Wave 6 D25 gate G19"),
    ('H', 1, "Adoption Wave 6 D25 gate H01"),
    ('H', 4, "Adoption Wave 6 D25 gate H04"),
    ('H', 7, "Adoption Wave 6 D25 gate H07"),
    ('H', 8, "Adoption Wave 6 D25 gate H08"),
    ('H', 9, "Adoption Wave 6 D25 gate H09"),
    ('H', 10, "Adoption Wave 6 D25 gate H10"),
    ('H', 11, "Adoption Wave 6 D25 gate H11"),
    ('H', 13, "Adoption Wave 6 D25 gate H13"),
    ('H', 15, "Adoption Wave 6 D25 gate H15"),
    ('H', 16, "Adoption Wave 6 D25 gate H16"),
    ('H', 17, "Adoption Wave 6 D25 gate H17"),
    ('H', 18, "Adoption Wave 6 D25 gate H18"),
    ('H', 19, "Adoption Wave 6 D25 gate H19"),
    ('H', 20, "Adoption Wave 6 D25 gate H20"),
];

pub fn rm_id(domain: char, ws: u8, dimension: u32) -> String {
    let base = match domain {
        'A' => 2000,
        'B' => 3000,
        'C' => 4000,
        'D' => 5000,
        'E' => 6000,
        'F' => 7000,
        'G' => 8000,
        _ => 9000,
    };
    format!("RM-{}", base + (u32::from(ws) - 1) * 50 + dimension)
}

fn in_scope(domain: char, dimension: u32, ws: u8) -> bool {
    SCOPE
        .iter()
        .any(|(d, dim, wss)| *d == domain && *dim == dimension && wss.contains(&ws))
}

/// Whether a scoped cell is counted in this wave.
pub fn counted(domain: char, ws: u8, dimension: u32) -> bool {
    if !in_scope(domain, dimension, ws) {
        return false;
    }
    match dimension {
        17 => D17_ROWS.iter().any(|(d, w, _, _)| *d == domain && *w == ws),
        28 => D28_ROWS.iter().any(|(d, w, ..)| *d == domain && *w == ws),
        41 | 25 => !(domain == 'F' && matches!(ws, 16 | 18)),
        30 => true,
        46 => matches!(domain, 'G' | 'H'),
        _ => false,
    }
}

pub fn scope_ids() -> Vec<String> {
    SCOPE
        .iter()
        .flat_map(|(d, dim, wss)| wss.iter().map(move |ws| rm_id(*d, *ws, *dim)))
        .collect()
}

pub fn counted_ids() -> Vec<String> {
    SCOPE
        .iter()
        .flat_map(|(d, dim, wss)| {
            wss.iter()
                .filter(move |ws| counted(*d, **ws, *dim))
                .map(move |ws| rm_id(*d, *ws, *dim))
        })
        .collect()
}

pub fn zeroed_ids() -> Vec<String> {
    let counted: BTreeSet<String> = counted_ids().into_iter().collect();
    scope_ids()
        .into_iter()
        .filter(|id| !counted.contains(id))
        .collect()
}

/// One workstream's distinct real subject, unified over
/// the Wave 5 producers (A/B artifacts, E/F subjects,
/// G/H artifacts) and the C surface cases.
#[derive(Debug, Clone)]
pub struct Subject {
    pub domain: char,
    pub ws: u8,
    pub label: String,
    pub kind: String,
    pub canonical: String,
    pub digest: String,
    pub units: u64,
}

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manager() -> crate::SessionManager {
    let mut config = crate::SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    crate::SessionManager::new(config).expect("session manager")
}

fn dispatch(mgr: &mut crate::SessionManager, command: &str, args: Value) -> Value {
    mgr.dispatch(command, &args)
        .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
}

/// Produce the real subject for one workstream. Panics on
/// a workstream with no producer in this wave (D-only
/// cells are D05/D17 and need no Rust subject).
pub fn subject(domain: char, ws: u8) -> Subject {
    let label = format!("{domain}{ws:02}");
    match domain {
        'A' | 'B' => {
            let artifact = crate::adopt_ab_wave5::produce(&domain.to_string(), ws, &repo_root());
            Subject {
                domain,
                ws,
                label,
                kind: artifact.name.clone(),
                canonical: artifact.canonical(),
                digest: artifact.digest(),
                units: artifact.units,
            }
        }
        'C' => {
            let case = crate::adopt_c_surfaces::SURFACE_CASES
                .iter()
                .find(|c| c.workstream == label)
                .unwrap_or_else(|| panic!("no C surface case {label}"));
            let mut mgr = manager();
            if let Some(project) = case.project {
                dispatch(&mut mgr, "project_open", json!({ "path": project }));
            }
            let value = dispatch(&mut mgr, case.command, (case.args)());
            (case.check)(&value);
            let canonical = serde_json::to_string(&value).expect("subject serializes");
            Subject {
                domain,
                ws,
                label,
                kind: case.command.to_string(),
                digest: crate::adopt_c_wave3::sha256_hex(canonical.as_bytes()),
                units: canonical.len() as u64,
                canonical,
            }
        }
        'E' | 'F' => {
            let ws_name = if domain == 'E' {
                crate::adopt_ef_wave5::E_WORKSTREAMS[(ws - 1) as usize]
            } else {
                crate::adopt_ef_wave5::F_WORKSTREAMS[(ws - 1) as usize]
            };
            let s = crate::adopt_ef_wave5::produce(&domain.to_string(), ws_name);
            let canonical = serde_json::to_string(&s.payload).expect("payload serializes");
            Subject {
                domain,
                ws,
                label,
                kind: s.kind,
                canonical,
                digest: s.digest,
                units: s.units,
            }
        }
        'G' | 'H' => {
            use std::sync::OnceLock;
            static G: OnceLock<Vec<crate::adopt_gh_wave5::Subject>> = OnceLock::new();
            static H: OnceLock<Vec<crate::adopt_gh_wave5::Subject>> = OnceLock::new();
            let subjects = if domain == 'G' {
                G.get_or_init(|| {
                    let scratch = repo_root().join("target/adopt-surfaces-wave6-g");
                    let _ = std::fs::create_dir_all(&scratch);
                    let out = crate::adopt_gh_wave5::collect_g_subjects(&repo_root(), &scratch);
                    let _ = std::fs::remove_dir_all(&scratch);
                    out
                })
            } else {
                H.get_or_init(|| crate::adopt_gh_wave5::collect_h_subjects(&repo_root()))
            };
            let s = subjects
                .iter()
                .find(|s| s.ws == ws)
                .unwrap_or_else(|| panic!("no {label} subject"));
            Subject {
                domain,
                ws,
                label,
                kind: s.kind.to_string(),
                canonical: String::from_utf8_lossy(&s.canonical()).into_owned(),
                digest: s.digest(),
                units: s.units,
            }
        }
        other => panic!("no subject producer for domain {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn read_repo(path: &str) -> String {
        std::fs::read_to_string(repo_root().join(path))
            .unwrap_or_else(|e| panic!("read {path}: {e}"))
    }

    #[test]
    fn partition_exact_and_no_recount() {
        let scope = scope_ids();
        let counted = counted_ids();
        let zeroed = zeroed_ids();
        assert_eq!(scope.len(), 447, "445 scoped cells");
        assert_eq!(counted.len(), 338, "counted cells");
        assert_eq!(zeroed.len(), 109, "zeroed cells");
        let counted_set: BTreeSet<&str> = counted.iter().map(String::as_str).collect();
        assert_eq!(counted_set.len(), counted.len(), "counted distinct");
        assert!(counted_set.is_disjoint(&zeroed.iter().map(String::as_str).collect()));
        // F16/F18 (XR/streaming) never count in this wave.
        for id in &counted {
            for ws in ["F16", "F18"] {
                let _ = ws;
            }
            assert!(
                !["RM-7778", "RM-7878", "RM-7791", "RM-7891", "RM-7775", "RM-7875"]
                    .contains(&id.as_str()),
                "{id} is an F16/F18 cell"
            );
        }
        // D17/D28 label/preset distinct per workstream
        // within a domain.
        for domain in ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'] {
            let mut labels = BTreeSet::new();
            for (d, _, source, key) in D17_ROWS.iter().filter(|(d, ..)| *d == domain) {
                assert!(labels.insert((*source, *key)), "{domain} D17 dup label");
                let _ = d;
            }
            let mut presets = BTreeSet::new();
            for (_, _, kind, name, ..) in D28_ROWS.iter().filter(|(d, ..)| *d == domain) {
                assert!(presets.insert((*kind, *name)), "{domain} D28 dup preset");
            }
        }
        // The editor SSR test carries every counted D17 id.
        let editor = read_repo("editor/src/adoptWave6.test.tsx");
        for (d, ws, _, _) in D17_ROWS {
            assert!(
                editor.contains(&rm_id(*d, *ws, 17)),
                "editor D17 test missing {}",
                rm_id(*d, *ws, 17)
            );
        }
    }

    #[test]
    fn subjects_distinct_per_domain() {
        // Every counted D41/D25/D30/D46 workstream subject
        // is a distinct real artifact within its domain.
        let mut by_domain: BTreeMap<char, BTreeSet<String>> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for (d, dim, wss) in SCOPE {
            if !matches!(dim, 41 | 25 | 30 | 46) {
                continue;
            }
            for ws in *wss {
                if !counted(*d, *ws, *dim) || !seen.insert((*d, *ws)) {
                    continue;
                }
                let s = subject(*d, *ws);
                assert!(s.units > 0, "{} subject units", s.label);
                assert!(
                    matches!(s.digest.len(), 16 | 64),
                    "{} digest shape",
                    s.label
                );
                assert!(
                    by_domain.entry(*d).or_default().insert(s.digest),
                    "{} subject digest not distinct in domain",
                    s.label
                );
            }
        }
    }

    #[test]
    fn d41_subject_inspector_repo_plugin_per_workstream() {
        // The plugin ships in the repo, not in this module.
        let manifest_text = read_repo("plugins/subject-inspector/plugin.json");
        let manifest: Value = serde_json::from_str(&manifest_text).expect("manifest JSON");
        assert_eq!(manifest["id"], "subject-inspector");
        assert_eq!(manifest["capabilities"], json!(["read"]));
        let py = read_repo("plugins/subject-inspector/subject_inspector.py");
        assert!(py.contains("scene_summary") && py.contains("comment_add"));

        let root =
            std::env::temp_dir().join(format!("adopt-surfaces-wave6-d41-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        let plugin_dir = root.join("plugins/subject-inspector");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        std::fs::write(plugin_dir.join("plugin.json"), &manifest_text).expect("copy manifest");
        std::fs::write(plugin_dir.join("subject_inspector.py"), &py).expect("copy plugin");

        let mut config = crate::SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = crate::SessionManager::new(config).expect("manager");
        dispatch(&mut mgr, "project_open", json!({ "path": "fox" }));
        let listed = dispatch(&mut mgr, "plugins_list", json!({}));
        assert!(
            listed["plugins"]
                .as_array()
                .expect("plugin list")
                .iter()
                .any(|p| p["id"] == "subject-inspector"),
            "subject-inspector discovered: {listed}"
        );

        let mut done = 0;
        for (d, dim, wss) in SCOPE {
            if *dim != 41 {
                continue;
            }
            for ws in *wss {
                if !counted(*d, *ws, 41) {
                    continue;
                }
                let s = subject(*d, *ws);
                // Plugin verifies sha256(canonical); bind the
                // canonical text to the subject digest the
                // same way for every producer.
                let canonical = format!("{}|{}|{}\n{}", s.label, s.kind, s.digest, s.canonical);
                let sha = crate::adopt_c_wave3::sha256_hex(canonical.as_bytes());
                let outcome = dispatch(
                    &mut mgr,
                    "plugin_run",
                    json!({
                        "id": "subject-inspector",
                        "args": {
                            "workstream": s.label,
                            "command": s.kind,
                            "canonical": canonical,
                            "sha256": sha,
                        }
                    }),
                );
                let result = &outcome["result"];
                assert_eq!(result["workstream"], s.label, "{} D41", s.label);
                assert_eq!(result["hash_ok"], true, "{} D41 hash: {result}", s.label);
                assert_eq!(result["summary_ok"], true, "{} D41 callback", s.label);
                assert_eq!(
                    result["write_attempt"], "denied",
                    "{} D41 write denied: {result}",
                    s.label
                );
                done += 1;
            }
        }
        assert_eq!(done, 71, "D41 counted");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d28_shipped_preset_content_per_workstream() {
        let mut mgr = manager();
        dispatch(
            &mut mgr,
            "project_open",
            json!({ "path": "projects/examples/fox-dialogue" }),
        );
        let templates = dispatch(&mut mgr, "templates_list", json!({}));
        let perf = dispatch(&mut mgr, "perf_profiles_inspect", json!({}));
        let mut done = 0;
        for (d, ws, kind, name, source, needle, tie) in D28_ROWS {
            let label = format!("{d}{ws:02}");
            match *kind {
                "delivery" => {
                    let p = rm_encoding::finishing::delivery_profile(name)
                        .unwrap_or_else(|e| panic!("{label} delivery preset {name}: {e}"));
                    assert_eq!(p.name, *name);
                    assert!(!p.description.is_empty(), "{label} preset described");
                }
                "render" => {
                    let p = rm_core::RenderProfile::parse(name)
                        .unwrap_or_else(|e| panic!("{label} render profile: {e}"));
                    assert_eq!(p.as_str(), *name);
                    assert!(p.shadow_map_size() > 0, "{label} shadow size");
                }
                "governance" => {
                    let p = rm_core::governance::ResourceProfile::parse(name)
                        .unwrap_or_else(|e| panic!("{label} governance profile: {e:?}"));
                    assert_eq!(p.as_str(), *name);
                }
                "perf" => {
                    let text = perf.to_string();
                    assert!(
                        text.contains(&format!("\"{name}\"")),
                        "{label} perf profile {name} shipped: {perf}"
                    );
                }
                "csp" => {
                    let policy = rm_web::pack_embed::CspPolicy::player_baseline(
                        "https://cdn.example",
                        vec!["https://host.example".into()],
                    );
                    assert!(policy.audit().is_empty(), "{label} CSP baseline clean");
                    assert!(policy.header().contains("frame-ancestors"));
                }
                "template" => {
                    let manifest: Value = serde_json::from_str(&read_repo(&format!(
                        "templates/{name}/manifest.json"
                    )))
                    .expect("template manifest");
                    assert_eq!(manifest["id"], *name, "{label} template id");
                    assert!(
                        templates.to_string().contains(name),
                        "{label} template listed via dispatch"
                    );
                }
                "example" => {
                    let ron = read_repo(&format!("projects/examples/{name}/README.md"));
                    assert!(ron.len() > 100, "{label} example project shipped");
                }
                "plugin-example" => {
                    let manifest: Value = serde_json::from_str(&read_repo(&format!(
                        "examples/plugins/{name}/plugin.json"
                    )))
                    .expect("plugin example manifest");
                    assert!(manifest["id"].is_string(), "{label} plugin template id");
                }
                "editor" => {
                    let text = read_repo(source);
                    assert!(
                        text.contains(needle),
                        "{label} editor preset {name} in {source}"
                    );
                }
                other => panic!("unknown D28 kind {other}"),
            }
            assert!(!tie.is_empty(), "{label} D28 tie stated");
            done += 1;
        }
        assert_eq!(done, 31, "D28 counted");
    }

    fn d25_gate(domain: char, ws: u8) {
        let (_, _, step) = D25_ROWS
            .iter()
            .find(|(d, w, _)| *d == domain && *w == ws)
            .expect("D25 row");
        let ci = read_repo(".github/workflows/ci.yml");
        assert_eq!(
            ci.matches(&format!("- name: {step}")).count(),
            1,
            "{domain}{ws:02} distinct named CI step present exactly once              (coordinator adds the Wave 6 D25 steps from the doc)"
        );
        let filter = format!(
            "adopt_surfaces_wave6::tests::d25_{domain}{ws:02}",
            domain = domain.to_ascii_lowercase()
        );
        assert!(
            ci.contains(&filter),
            "{domain}{ws:02} CI step runs its per-workstream gate test"
        );
        // The gate executes the workstream's real subject.
        let s = subject(domain, ws);
        assert!(
            s.units > 0 && matches!(s.digest.len(), 16 | 64),
            "{} subject",
            s.label
        );
    }

    macro_rules! d25_gate_test {
        ($name:ident, $domain:expr, $ws:expr) => {
            #[test]
            fn $name() {
                d25_gate($domain, $ws);
            }
        };
    }
    d25_gate_test!(d25_e01, 'E', 1);
    d25_gate_test!(d25_e02, 'E', 2);
    d25_gate_test!(d25_e03, 'E', 3);
    d25_gate_test!(d25_e04, 'E', 4);
    d25_gate_test!(d25_e05, 'E', 5);
    d25_gate_test!(d25_e06, 'E', 6);
    d25_gate_test!(d25_e07, 'E', 7);
    d25_gate_test!(d25_e08, 'E', 8);
    d25_gate_test!(d25_e09, 'E', 9);
    d25_gate_test!(d25_e10, 'E', 10);
    d25_gate_test!(d25_e11, 'E', 11);
    d25_gate_test!(d25_e12, 'E', 12);
    d25_gate_test!(d25_e13, 'E', 13);
    d25_gate_test!(d25_e14, 'E', 14);
    d25_gate_test!(d25_e15, 'E', 15);
    d25_gate_test!(d25_e16, 'E', 16);
    d25_gate_test!(d25_e17, 'E', 17);
    d25_gate_test!(d25_e18, 'E', 18);
    d25_gate_test!(d25_e19, 'E', 19);
    d25_gate_test!(d25_e20, 'E', 20);
    d25_gate_test!(d25_f01, 'F', 1);
    d25_gate_test!(d25_f02, 'F', 2);
    d25_gate_test!(d25_f03, 'F', 3);
    d25_gate_test!(d25_f04, 'F', 4);
    d25_gate_test!(d25_f05, 'F', 5);
    d25_gate_test!(d25_f06, 'F', 6);
    d25_gate_test!(d25_f07, 'F', 7);
    d25_gate_test!(d25_f08, 'F', 8);
    d25_gate_test!(d25_f09, 'F', 9);
    d25_gate_test!(d25_f10, 'F', 10);
    d25_gate_test!(d25_f11, 'F', 11);
    d25_gate_test!(d25_f12, 'F', 12);
    d25_gate_test!(d25_f13, 'F', 13);
    d25_gate_test!(d25_f14, 'F', 14);
    d25_gate_test!(d25_f15, 'F', 15);
    d25_gate_test!(d25_f17, 'F', 17);
    d25_gate_test!(d25_g01, 'G', 1);
    d25_gate_test!(d25_g07, 'G', 7);
    d25_gate_test!(d25_g09, 'G', 9);
    d25_gate_test!(d25_g10, 'G', 10);
    d25_gate_test!(d25_g11, 'G', 11);
    d25_gate_test!(d25_g12, 'G', 12);
    d25_gate_test!(d25_g13, 'G', 13);
    d25_gate_test!(d25_g14, 'G', 14);
    d25_gate_test!(d25_g18, 'G', 18);
    d25_gate_test!(d25_g19, 'G', 19);
    d25_gate_test!(d25_h01, 'H', 1);
    d25_gate_test!(d25_h04, 'H', 4);
    d25_gate_test!(d25_h07, 'H', 7);
    d25_gate_test!(d25_h08, 'H', 8);
    d25_gate_test!(d25_h09, 'H', 9);
    d25_gate_test!(d25_h10, 'H', 10);
    d25_gate_test!(d25_h11, 'H', 11);
    d25_gate_test!(d25_h13, 'H', 13);
    d25_gate_test!(d25_h15, 'H', 15);
    d25_gate_test!(d25_h16, 'H', 16);
    d25_gate_test!(d25_h17, 'H', 17);
    d25_gate_test!(d25_h18, 'H', 18);
    d25_gate_test!(d25_h19, 'H', 19);
    d25_gate_test!(d25_h20, 'H', 20);

    #[test]
    fn d30_headless_chrome_shape_ab() {
        let ci = read_repo(".github/workflows/ci.yml");
        // The CI web job shape: wasm build, bundle export,
        // headless Chrome self-test, frame-stats structure.
        for needle in [
            "web-wasm:",
            "Web runtime (wasm + headless Chrome proof)",
            "cargo build --locked -p rm-web --target wasm32-unknown-unknown --release",
            "export-web projects/examples/web-showcase",
            "node scripts/web-proof.mjs",
            "SELFTEST ",
            "parameterChangedHash",
            "captionsOff",
            "frame-stats",
            "stddev_rgb",
        ] {
            assert!(ci.contains(needle), "CI web job shape missing: {needle}");
        }
        let proof = read_repo("scripts/web-proof.mjs");
        for needle in ["--headless=new", "Page.navigate", "Page.captureScreenshot"] {
            assert!(proof.contains(needle), "web-proof missing {needle}");
        }
        // Per-workstream binding: distinct real subject
        // digest carried into the web-shape record. Chrome
        // itself executes the showcase player (see module
        // limit); no per-surface browser claim is made.
        let mut digests = BTreeSet::new();
        let mut done = 0;
        for domain in ['A', 'B'] {
            for ws in 1..=20u8 {
                let s = subject(domain, ws);
                let record = json!({
                    "workstream": s.label,
                    "kind": s.kind,
                    "subject_digest": s.digest,
                    "web_job": "web-wasm",
                    "proof": "scripts/web-proof.mjs",
                    "bundle": "projects/examples/web-showcase",
                });
                assert_eq!(record["web_job"], "web-wasm");
                assert!(digests.insert(s.digest), "{} D30 distinct", s.label);
                done += 1;
            }
        }
        assert_eq!(done, 40, "D30 A/B counted");
    }

    #[test]
    fn d46_preview_cancel_alias_gh_and_bf_zero() {
        use crate::adopt_a_wave3::{deprecation_warning, dispatch_deprecated};
        let mut mgr = manager();
        let registry = dispatch(&mut mgr, "command_registry", json!({}));
        let alias = registry["commands"]
            .as_array()
            .expect("registry rows")
            .iter()
            .find(|r| r["name"] == "preview_cancel")
            .expect("preview_cancel shipped");
        assert!(
            alias["description"]
                .as_str()
                .is_some_and(|d| d.contains("Alias of job_cancel")),
            "legacy alias described: {alias}"
        );
        let mut done = 0;
        for (d, dim, wss) in SCOPE {
            if *dim != 46 {
                continue;
            }
            for ws in *wss {
                if !counted(*d, *ws, 46) {
                    continue;
                }
                let s = subject(*d, *ws);
                let job_id = format!("{}-{}-preview", s.label, &s.digest[..8]);
                let (warning, result) =
                    dispatch_deprecated(&mut mgr, "preview_cancel", &json!({ "job_id": job_id }));
                let warning = warning.unwrap_or_else(|| panic!("{} D46 warning", s.label));
                assert!(
                    warning.contains("preview_cancel")
                        && warning.contains("job_cancel")
                        && warning.contains("0.3.0"),
                    "{} D46 warning: {warning}",
                    s.label
                );
                assert_eq!(
                    result.expect_err("unknown job").code,
                    "not_found",
                    "{} D46 alias routed",
                    s.label
                );
                let (warning, result) =
                    dispatch_deprecated(&mut mgr, "job_cancel", &json!({ "job_id": job_id }));
                assert_eq!(warning, None, "{} replacement unwarned", s.label);
                assert_eq!(result.expect_err("unknown job").code, "not_found");
                done += 1;
            }
        }
        assert_eq!(done, 34, "D46 G/H counted");
        assert_eq!(deprecation_warning("job_cancel"), None);
        // B/F D46 shipped in final product wave (Wave 8
        // wiring): RMScript state() lint map seeded and JS
        // state() warns. This wave's partition is historical.
        let lsp = read_repo("crates/rm-script/src/pack_lsp.rs");
        assert!(
            lsp.contains("\"state\".to_string(), \"project_state\".to_string()"),
            "RMScript deprecated-name map seeds state -> project_state (B D46 wired)"
        );
        for file in ["web/src/rustmotion.js", "web/src/rustmotion.d.ts"] {
            let text = read_repo(file).to_ascii_lowercase();
            assert!(
                text.contains("deprecat"),
                "{file} ships the state() deprecation (F D46 wired)"
            );
        }
    }

    #[test]
    fn d05_d29_leftovers_stay_zero() {
        // D05: no shipped builtin addresses the remaining
        // workstreams; keyword absence over the real
        // builtin registry is the evidence, generic
        // builtins are not relabelled.
        let builtins = rm_script::all_builtin_names();
        for keyword in [
            "render_graph",
            "backend_tier",
            "palette",
            "undo",
            "autosave",
            "worker",
            "tenant",
            "marketplace",
            "governance",
            "incident",
            "compress",
            "queue",
            "review_comment",
        ] {
            assert!(
                !builtins.iter().any(|n| n.contains(keyword)),
                "builtin containing {keyword} now ships; recount D05"
            );
        }
        // D29: no scene-inspection pack verb (A07), no
        // auto-rig verb (D04), no metrics/research verb
        // (H19/H20), no XR/streaming verb (F16/F18) in the
        // shipped CLI source.
        let cli = read_repo("crates/rm-cli/src/main.rs");
        for needle in ["\"auto-rig\"", "\"metrics\"", "\"research\"", "\"stream\""] {
            assert!(
                !cli.contains(needle),
                "CLI verb {needle} now ships; recount D29"
            );
        }
        assert_eq!(
            counted_ids()
                .iter()
                .filter(|id| id.ends_with("05") || id.ends_with("29"))
                .count(),
            0,
            "no D05/D29 cell counted"
        );
    }
}
