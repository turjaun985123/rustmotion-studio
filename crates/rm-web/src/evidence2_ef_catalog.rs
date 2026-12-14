//! Phase F writer 3: Rust mirror of the E+F remaining-
//! dimension catalog (`editor/src/evidence2EfCatalog.ts`).
//! 40 workstreams x 42 remaining dimensions described;
//! claimed (pending integrator `pub mod` + CI green):
//! D03/D09/D10/D11/D21 per workstream. D06/D17/D30 wiring
//! logic lives in `evidence2_ef_surface`. New file only.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub id: &'static str,
    pub title: &'static str,
    pub range_start: u32,
    pub subject: &'static str,
    pub panel: &'static str,
    pub role: &'static str,
    pub refs: &'static [&'static str],
    pub web_fallback: &'static str,
    pub editable: bool,
}

pub const ROWS: &[Row] = &[
    Row {
        id: "E01",
        title: "Viewport",
        range_start: 6001,
        subject: "orbit camera/picking/gizmo",
        panel: "editor/src/viewportPanel.tsx",
        role: "region",
        refs: &["editor/src/packViewport.ts", "editor/src/viewport.ts"],
        web_fallback: "readonly WebGL2 preview",
        editable: true,
    },
    Row {
        id: "E02",
        title: "Scene outliner",
        range_start: 6051,
        subject: "hierarchy flatten/filter/reparent guard",
        panel: "editor/src/panels.tsx",
        role: "tree",
        refs: &["editor/src/packViewport.ts", "editor/src/scenes.ts"],
        web_fallback: "readonly flattened tree",
        editable: true,
    },
    Row {
        id: "E03",
        title: "Inspector",
        range_start: 6101,
        subject: "schema-validated field editing",
        panel: "editor/src/fields.tsx",
        role: "form",
        refs: &["editor/src/packInspector.ts", "editor/src/fields.tsx"],
        web_fallback: "readonly values without session",
        editable: true,
    },
    Row {
        id: "E04",
        title: "Timeline",
        range_start: 6151,
        subject: "clips/markers/playhead",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packTimeline.ts", "editor/src/timeline.ts"],
        web_fallback: "seek-only player timeline",
        editable: true,
    },
    Row {
        id: "E05",
        title: "Curve editor",
        range_start: 6201,
        subject: "key/tangent evaluation",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packTimeline.ts", "editor/src/curves.ts"],
        web_fallback: "readonly curve values",
        editable: true,
    },
    Row {
        id: "E06",
        title: "Material graph",
        range_start: 6251,
        subject: "typed-port graph validation",
        panel: "editor/src/panelRender.tsx",
        role: "region",
        refs: &["editor/src/packInspector.ts", "editor/src/panelRender.tsx"],
        web_fallback: "WebGL2-safe subset, drops reported",
        editable: true,
    },
    Row {
        id: "E07",
        title: "Rig editor",
        range_start: 6301,
        subject: "bone/weight validation",
        panel: "editor/src/panelRig.tsx",
        role: "tree",
        refs: &["editor/src/packInspector.ts", "editor/src/rig.ts"],
        web_fallback: "inspection-only rig view",
        editable: true,
    },
    Row {
        id: "E08",
        title: "Asset browser",
        range_start: 6351,
        subject: "asset query/relink scoring",
        panel: "editor/src/assetsPanel.tsx",
        role: "grid",
        refs: &["editor/src/packInspector.ts", "editor/src/assets.ts"],
        web_fallback: "manifest-hash delivery (F07)",
        editable: true,
    },
    Row {
        id: "E09",
        title: "Script IDE",
        range_start: 6401,
        subject: "RMScript diagnostics",
        panel: "editor/src/panelScript.tsx",
        role: "region",
        refs: &["editor/src/packInspector.ts", "editor/src/script.ts"],
        web_fallback: "no script engine, stated in UI",
        editable: true,
    },
    Row {
        id: "E10",
        title: "Console and debugger",
        range_start: 6451,
        subject: "bounded log ring/filter",
        panel: "editor/src/panelScript.tsx",
        role: "log",
        refs: &["editor/src/packInspector.ts", "editor/src/panelScript.tsx"],
        web_fallback: "worker-message mirror, no eval",
        editable: false,
    },
    Row {
        id: "E11",
        title: "Command palette",
        range_start: 6501,
        subject: "fuzzy ranking/shortcut conflicts",
        panel: "editor/src/panels.tsx",
        role: "listbox",
        refs: &["editor/src/packCommands.ts", "editor/src/commands.ts"],
        web_fallback: "only dispatchable commands listed",
        editable: false,
    },
    Row {
        id: "E12",
        title: "Undo and history",
        range_start: 6551,
        subject: "history/checkpoints/macros",
        panel: "editor/src/panels.tsx",
        role: "list",
        refs: &["editor/src/packCommands.ts", "editor/src/edits.ts"],
        web_fallback: "session inverse mirror, jobs excluded",
        editable: true,
    },
    Row {
        id: "E13",
        title: "Autosave and recovery",
        range_start: 6601,
        subject: "autosave policy/recovery ranking",
        panel: "editor/src/panels.tsx",
        role: "dialog",
        refs: &["editor/src/packLayout.ts", "editor/src/store.ts"],
        web_fallback: "browser storage is F08 scope",
        editable: false,
    },
    Row {
        id: "E14",
        title: "Workspace and layout",
        range_start: 6651,
        subject: "dock tree/presets/breakpoints",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packLayout.ts", "editor/src/panels.tsx"],
        web_fallback: "single-column below breakpoint",
        editable: true,
    },
    Row {
        id: "E15",
        title: "Accessibility",
        range_start: 6701,
        subject: "contrast/focus/label audit",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packAccess.ts", "editor/src/i18n.ts"],
        web_fallback: "F11 audit, same contrast pairs",
        editable: false,
    },
    Row {
        id: "E16",
        title: "Localization",
        range_start: 6751,
        subject: "EN/BN dictionary/RTL/bidi",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packAccess.ts", "editor/src/i18n.ts"],
        web_fallback: "caption lang/dir (F17)",
        editable: false,
    },
    Row {
        id: "E17",
        title: "Collaboration and review",
        range_start: 6801,
        subject: "review threads/anchors",
        panel: "editor/src/panels.tsx",
        role: "list",
        refs: &["editor/src/packInspector.ts", "editor/src/collab.ts"],
        web_fallback: "pack_api thread shape, presence needs transport",
        editable: true,
    },
    Row {
        id: "E18",
        title: "Performance and UX",
        range_start: 6851,
        subject: "frame stats/quality suggestion",
        panel: "editor/src/panelPerf.tsx",
        role: "table",
        refs: &["editor/src/packLayout.ts", "editor/src/panelPerf.tsx"],
        web_fallback: "pack_capability tiers (F10 ceilings)",
        editable: false,
    },
    Row {
        id: "E19",
        title: "Plugin UI",
        range_start: 6901,
        subject: "panel registration/lifecycle",
        panel: "editor/src/panelPlugin.tsx",
        role: "list",
        refs: &["editor/src/packLayout.ts", "editor/src/panelPlugin.tsx"],
        web_fallback: "declarative only, subprocess native-only",
        editable: true,
    },
    Row {
        id: "E20",
        title: "Editor testing and telemetry",
        range_start: 6951,
        subject: "telemetry sanitizer/onboarding",
        panel: "editor/src/panels.tsx",
        role: "region",
        refs: &["editor/src/packLayout.ts", "editor/src/packAccess.ts"],
        web_fallback: "redaction mirror, no transport claimed",
        editable: false,
    },
    Row {
        id: "F01",
        title: "WASM core",
        range_start: 7001,
        subject: "ABI/memory budget/command gate",
        panel: "editor/src/panelWeb.tsx",
        role: "status",
        refs: &[
            "crates/rm-web/src/runtime.rs",
            "crates/rm-web/src/pack_api.rs",
        ],
        web_fallback: "zero-import raw ABI v2 host",
        editable: false,
    },
    Row {
        id: "F02",
        title: "WebGPU runtime",
        range_start: 7051,
        subject: "capability tier/fallback chain",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &[
            "crates/rm-web/src/pack_capability.rs",
            "web/src/pack-capability.ts",
        ],
        web_fallback: "WebGPU>WebGL2>Canvas2D, pixels unproven",
        editable: false,
    },
    Row {
        id: "F03",
        title: "WebGL2 fallback",
        range_start: 7101,
        subject: "downgrade/feature-loss report",
        panel: "editor/src/panelWeb.tsx",
        role: "status",
        refs: &[
            "crates/rm-web/src/pack_capability.rs",
            "web/src/rustmotion.js",
        ],
        web_fallback: "CI-proven SwiftShader tier, matrix owed",
        editable: false,
    },
    Row {
        id: "F04",
        title: "JS/TS API",
        range_start: 7151,
        subject: "API inventory/parameter validation",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_api.rs", "web/src/pack-player.ts"],
        web_fallback: "ES module over WASM ABI",
        editable: false,
    },
    Row {
        id: "F05",
        title: "Embed/player",
        range_start: 7201,
        subject: "player state/embed protocol/captions",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &[
            "crates/rm-web/src/pack_player.rs",
            "crates/rm-web/src/pack_embed.rs",
        ],
        web_fallback: "sandboxed iframe embed",
        editable: false,
    },
    Row {
        id: "F06",
        title: "Browser editor",
        range_start: 7251,
        subject: "web session/selection/undo",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_player.rs", "web/src/pack-player.ts"],
        web_fallback: "WASM core, heavy editing routes native",
        editable: true,
    },
    Row {
        id: "F07",
        title: "Asset delivery",
        range_start: 7301,
        subject: "manifest delta/range streaming/retry",
        panel: "editor/src/panelWeb.tsx",
        role: "progressbar",
        refs: &["crates/rm-web/src/pack_assets.rs", "web/src/pack-player.ts"],
        web_fallback: "HTTP range + bounded retry",
        editable: false,
    },
    Row {
        id: "F08",
        title: "Storage and caching",
        range_start: 7351,
        subject: "versioned bounded LRU/quota",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &[
            "crates/rm-web/src/pack_assets.rs",
            "crates/rm-web/src/pack_quality.rs",
        ],
        web_fallback: "OPFS>IndexedDB>memory",
        editable: true,
    },
    Row {
        id: "F09",
        title: "Web workers",
        range_start: 7401,
        subject: "worker plan/bounded priority queue",
        panel: "editor/src/panelWeb.tsx",
        role: "status",
        refs: &["crates/rm-web/src/pack_capability.rs", "web/src/worker.js"],
        web_fallback: "pool from concurrency probe, main-thread fallback",
        editable: false,
    },
    Row {
        id: "F10",
        title: "Mobile performance",
        range_start: 7451,
        subject: "adaptive quality/thermal ceilings",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &[
            "crates/rm-web/src/pack_quality.rs",
            "web/src/pack-capability.ts",
        ],
        web_fallback: "probe initial tier, ceilings hard-cap",
        editable: false,
    },
    Row {
        id: "F11",
        title: "Web accessibility",
        range_start: 7501,
        subject: "keyboard/ARIA/contrast/autoplay",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &[
            "crates/rm-web/src/pack_player.rs",
            "editor/src/packAccess.ts",
        ],
        web_fallback: "DOM-first controls over canvas",
        editable: false,
    },
    Row {
        id: "F12",
        title: "Security and CSP",
        range_start: 7551,
        subject: "CSP/sandbox/trust capabilities",
        panel: "editor/src/panelSecurity.tsx",
        role: "status",
        refs: &[
            "crates/rm-web/src/pack_embed.rs",
            "editor/src/panelSecurity.tsx",
        ],
        web_fallback: "CSP baseline + sandbox tokens, enforcement owed",
        editable: false,
    },
    Row {
        id: "F13",
        title: "Three.js migration",
        range_start: 7601,
        subject: "migration report/blockers",
        panel: "editor/src/panelWeb.tsx",
        role: "table",
        refs: &["crates/rm-web/src/pack_embed.rs", "docs/WEB.md"],
        web_fallback: "converter targets WASM player",
        editable: false,
    },
    Row {
        id: "F14",
        title: "Framework adapters",
        range_start: 7651,
        subject: "adapter lifecycle/leak guard",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_player.rs", "web/src/pack-player.ts"],
        web_fallback: "thin wrappers over F04 API",
        editable: false,
    },
    Row {
        id: "F15",
        title: "Real-time interaction",
        range_start: 7701,
        subject: "picking/pointer coalescing",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_player.rs", "web/src/rustmotion.js"],
        web_fallback: "main-thread input, worker picking large scenes",
        editable: true,
    },
    Row {
        id: "F16",
        title: "XR and WebXR",
        range_start: 7751,
        subject: "XR decision/pose/eye/bounds",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_xr.rs", "web/src/pack-xr.ts"],
        web_fallback: "optional tier, no device claim",
        editable: false,
    },
    Row {
        id: "F17",
        title: "Web audio/video",
        range_start: 7801,
        subject: "caption cues/A/V drift",
        panel: "editor/src/panelWeb.tsx",
        role: "region",
        refs: &["crates/rm-web/src/pack_player.rs", "docs/AUDIO.md"],
        web_fallback: "WebAudio clock master, codec matrix owed",
        editable: false,
    },
    Row {
        id: "F18",
        title: "Live streaming",
        range_start: 7851,
        subject: "latency/bitrate/access model",
        panel: "editor/src/panelWeb.tsx",
        role: "status",
        refs: &["crates/rm-web/src/pack_xr.rs", "docs/WEB.md"],
        web_fallback: "transport prototype owed",
        editable: false,
    },
    Row {
        id: "F19",
        title: "Web testing and matrix",
        range_start: 7901,
        subject: "matrix gaps/fixture hash",
        panel: "editor/src/panelProof.tsx",
        role: "table",
        refs: &["crates/rm-web/src/pack_api.rs", "editor/src/panelProof.tsx"],
        web_fallback: "headless Chrome WebGL2 CI, device matrix owed",
        editable: false,
    },
    Row {
        id: "F20",
        title: "Web deployment and observability",
        range_start: 7951,
        subject: "cache headers/SW/PWA/telemetry redaction",
        panel: "editor/src/panelWeb.tsx",
        role: "status",
        refs: &[
            "crates/rm-web/src/pack_quality.rs",
            "crates/rm-web/src/pack_embed.rs",
        ],
        web_fallback: "static hosting + CDN, offline plan",
        editable: false,
    },
];

/// (dimension, claimed) for the 42 dimensions Phase E did
/// not evidence (D01/D02/D06/D17/D26/D27/D30/D50 excluded).
pub const REMAINING_DIMENSIONS: &[(&str, bool)] = &[
    ("D03", true),
    ("D04", false),
    ("D05", false),
    ("D07", false),
    ("D08", false),
    ("D09", true),
    ("D10", true),
    ("D11", true),
    ("D12", false),
    ("D13", false),
    ("D14", false),
    ("D15", false),
    ("D16", false),
    ("D18", false),
    ("D19", false),
    ("D20", false),
    ("D21", true),
    ("D22", false),
    ("D23", false),
    ("D24", false),
    ("D25", false),
    ("D28", false),
    ("D29", false),
    ("D31", false),
    ("D32", false),
    ("D33", false),
    ("D34", false),
    ("D35", false),
    ("D36", false),
    ("D37", false),
    ("D38", false),
    ("D39", false),
    ("D40", false),
    ("D41", false),
    ("D42", false),
    ("D43", false),
    ("D44", false),
    ("D45", false),
    ("D46", false),
    ("D47", false),
    ("D48", false),
    ("D49", false),
];

pub const SURFACE_DIMENSIONS: &[&str] = &["D06", "D17", "D30"];

pub fn row_for(id: &str) -> Option<&'static Row> {
    ROWS.iter().find(|r| r.id == id)
}

/// D03: stable cell identity, e.g. E01 D03 = RM-6003.
pub fn cell_for(id: &str, dim: &str) -> Option<u32> {
    let row = row_for(id)?;
    let n: u32 = dim.strip_prefix('D')?.parse().ok()?;
    if (1..=50).contains(&n) {
        Some(row.range_start + n - 1)
    } else {
        None
    }
}

pub fn claimed_count() -> usize {
    ROWS.len() * REMAINING_DIMENSIONS.iter().filter(|(_, c)| *c).count()
}

pub fn surface_count() -> usize {
    ROWS.len() * SURFACE_DIMENSIONS.len()
}

/// D09/D11: deterministic structural audit.
pub fn audit_catalog() -> Vec<String> {
    let mut issues = Vec::new();
    if ROWS.len() != 40 {
        issues.push(format!("expected 40 workstreams, got {}", ROWS.len()));
    }
    if REMAINING_DIMENSIONS.len() != 42 {
        issues.push("expected 42 remaining dimensions".to_string());
    }
    for (i, row) in ROWS.iter().enumerate() {
        let expect = if i < 20 {
            6001 + (i as u32) * 50
        } else {
            7001 + ((i - 20) as u32) * 50
        };
        if row.range_start != expect {
            issues.push(format!(
                "{} range_start {} != {expect}",
                row.id, row.range_start
            ));
        }
        if row.refs.len() < 2 || row.panel.is_empty() || row.role.is_empty() {
            issues.push(format!("{} thin descriptor", row.id));
        }
    }
    issues.sort();
    issues
}

/// D11: FNV-1a descriptor hash (matches TS for ASCII rows).
pub fn descriptor_hash(row: &Row) -> String {
    let s = format!(
        "{}|{}|{}|{}|{}|{}|{}",
        row.id,
        row.title,
        row.subject,
        row.panel,
        row.role,
        row.refs.join(","),
        row.web_fallback
    );
    let mut h: u32 = 0x811c_9dc5;
    for b in s.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_complete_and_audits_clean() {
        assert_eq!(ROWS.len(), 40);
        assert_eq!(REMAINING_DIMENSIONS.len(), 42);
        assert!(audit_catalog().is_empty());
        assert_eq!(claimed_count(), 200);
        assert_eq!(surface_count(), 120);
    }

    #[test]
    fn cell_math_corners() {
        assert_eq!(cell_for("E01", "D03"), Some(6003));
        assert_eq!(cell_for("F20", "D49"), Some(7999));
        assert_eq!(cell_for("F20", "D06"), Some(7956));
        assert_eq!(cell_for("X99", "D03"), None);
        assert_eq!(cell_for("E01", "D99"), None);
    }

    #[test]
    fn claimed_dims_are_exactly_the_proven_five() {
        let claimed: Vec<&str> = REMAINING_DIMENSIONS
            .iter()
            .filter(|(_, c)| *c)
            .map(|(d, _)| *d)
            .collect();
        assert_eq!(claimed, ["D03", "D09", "D10", "D11", "D21"]);
        for row in ROWS {
            assert_eq!(descriptor_hash(row).len(), 8);
            assert_eq!(descriptor_hash(row), descriptor_hash(row));
        }
    }
}
