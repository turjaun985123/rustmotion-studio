//! Phase E writer 3: Rust mirror of the E+F evidence catalog
//! (`editor/src/evidenceEfCatalog.ts`, docs/mega/
//! e-ef-evidence.md). Concrete D01/D02/D06/D17/D26/D27/D30/
//! D50 evidence for the 40 workstreams E01..E20 + F01..F20
//! (RM-6001..8000), so the web runtime can serve/audit the
//! same grid the editor renders. Evidence, not closure:
//! cells count only after CI green + wiring + user verdicts
//! where hardware/display is involved. D50 owner is a role;
//! a named person is still to assign.
//!
//! New file only: the integrator declares
//! `pub mod evidence_ef_catalog;` in lib.rs (Phase E wiring).

/// The eight dimensions this slice evidences per workstream.
pub const EVIDENCE_DIMENSIONS: &[(&str, &str)] = &[
    ("D01", "User outcome and scope"),
    ("D02", "Domain model and schema"),
    ("D06", "Editor surface"),
    ("D17", "Accessibility and localization"),
    ("D26", "Documentation"),
    ("D27", "Tutorial and example"),
    ("D30", "Web runtime surface"),
    ("D50", "Ownership and runbook"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkstreamEvidence {
    pub id: &'static str,
    pub title: &'static str,
    pub domain: char,
    pub range_start: u32,
    /// D01
    pub outcome: &'static str,
    pub non_goal: &'static str,
    pub target_user: &'static str,
    /// D02
    pub schema: &'static str,
    pub invariants: &'static [&'static str],
    /// D06
    pub surface: &'static str,
    /// D17
    pub a11y: &'static str,
    /// D26 repo-relative doc path.
    pub doc: &'static str,
    /// D27 runnable steps.
    pub tutorial: &'static [&'static str],
    /// D30
    pub web: &'static str,
    /// D50 owner role (named person still to assign).
    pub owner_role: &'static str,
    /// D50
    pub runbook: &'static str,
}

pub const WORKSTREAM_EVIDENCE: &[WorkstreamEvidence] = &[
    WorkstreamEvidence {
        id: "E01", title: "Viewport", domain: 'E', range_start: 6001,
        outcome: "Animator orbits, picks and gizmo-edits the live scene without leaving the editor",
        non_goal: "No final-quality render claim from the preview tier", target_user: "animator",
        schema: "ViewportState v1 (camera, selection, gizmo mode)",
        invariants: &["distance and pitch stay clamped", "picking ray and marquee use the same NDC transform"],
        surface: "Viewport panel: orbit/pan/dolly, named views, gizmo overlay, quality-mode selector",
        a11y: "Keyboard orbit/frame-selected, visible focus ring, gizmo mode announced, EN/BN labels", doc: "docs/VIEWPORT.md",
        tutorial: &["Open demo project", "frame selection, drag X gizmo with snap on, undo"],
        web: "Browser demo is read-only preview; Tauri viewport is authoritative, WebGL2 fallback labelled",
        owner_role: "editor-viewport", runbook: "If picking drifts: check NDC aspect, rerun packViewport tests in CI, escalate to render owner",
    },
    WorkstreamEvidence {
        id: "E02", title: "Scene outliner", domain: 'E', range_start: 6051,
        outcome: "Large hierarchies stay searchable and safe to reparent",
        non_goal: "No silent deletion of locked or referenced nodes", target_user: "scene assembler",
        schema: "OutlinerNode v1 (uid, parent, kind, visible, locked)",
        invariants: &["parent graph is acyclic", "filter keeps ancestors of matches"],
        surface: "Outliner tree with search, group-by-kind, visibility/lock toggles",
        a11y: "Tree role with arrow/Home/End navigation, expanded state announced, Bangla node names untruncated", doc: "docs/EDITOR.md",
        tutorial: &["Filter demo scene by kind", "hide a group, verify children cascade, clear filter"],
        web: "Web review shows same flattened order; editing disabled without session",
        owner_role: "editor-outliner", runbook: "Cycle report: capture uid path, block reparent, escalate to session owner",
    },
    WorkstreamEvidence {
        id: "E03", title: "Inspector", domain: 'E', range_start: 6101,
        outcome: "Every model type edits through schema-validated fields, never raw JSON",
        non_goal: "No unvalidated free-form property writes", target_user: "animator / TD",
        schema: "FieldSchema v1 (path, kind, range, enum, group)",
        invariants: &["values validate before dispatch", "multi-select mixed values never overwrite untouched fields"],
        surface: "Inspector panel grouped by schema with mixed-value indicator",
        a11y: "Each control labelled with unit and range; errors linked via aria-describedby; BN numerals accepted", doc: "docs/EDITOR.md",
        tutorial: &["Select two objects", "change shared opacity, confirm mixed field stays mixed"],
        web: "Browser inspector is read-only unless session bridge present; values mirror session state",
        owner_role: "editor-inspector", runbook: "Schema drift: compare FieldSchema against rm-core model, add fixture, escalate to model owner",
    },
    WorkstreamEvidence {
        id: "E04", title: "Timeline", domain: 'E', range_start: 6151,
        outcome: "Tracks, clips, keys, markers and playback share one frame-accurate timeline",
        non_goal: "No second hidden playhead per panel", target_user: "editor / animator",
        schema: "TimelineView v1 (window, clips, markers, loop)",
        invariants: &["clip trim never inverts range", "ripple preserves relative offsets"],
        surface: "Timeline panel: ruler, clip drag/trim/split, marker lane, loop controls",
        a11y: "Playhead frame announced; keyboard nudge/trim; timecode in EN or BN digits", doc: "docs/EDITOR.md",
        tutorial: &["Split a clip at playhead", "ripple-delete gap", "play loop range"],
        web: "Web player seeks same frame numbers; editing needs browser-editor session (F06)",
        owner_role: "editor-timeline", runbook: "Overlap after ripple: export clip list, run packTimeline tests, escalate to animation owner",
    },
    WorkstreamEvidence {
        id: "E05", title: "Curve editor", domain: 'E', range_start: 6201,
        outcome: "Multi-channel curves and tangents are precise and responsive",
        non_goal: "No baking that destroys source keys without a copy", target_user: "animator",
        schema: "CurveChannel v1 (keys, tangents, interpolation)",
        invariants: &["key times strictly increasing", "evaluation deterministic at key times"],
        surface: "Curve canvas with channel list, tangent handles, simplify/bake actions",
        a11y: "Channel list keyboard-operable; selected key values editable as numbers; reduced-motion disables smoothing animation", doc: "docs/ANIMATION.md",
        tutorial: &["Add three keys", "switch linear to auto", "bake a copy and compare values"],
        web: "Web shows curve values read-only; evaluation math shared with packTimeline",
        owner_role: "editor-curves", runbook: "Value jump: capture channel JSON, check tangent mode, escalate to animation owner",
    },
    WorkstreamEvidence {
        id: "E06", title: "Material graph", domain: 'E', range_start: 6251,
        outcome: "Visual material authoring with live preview and compile errors at the node",
        non_goal: "No shader code injection through node parameters", target_user: "look artist",
        schema: "MaterialGraph v1 (nodes, typed ports, edges)",
        invariants: &["graph is acyclic", "each input has at most one driver", "port widening only per table"],
        surface: "Node canvas, port drag, downstream recompile highlight, error badges",
        a11y: "Node list alternative to canvas; ports labelled by type; errors not colour-only", doc: "docs/RENDERING.md",
        tutorial: &["Wire colour into emissive", "force a type mismatch", "read the node error"],
        web: "Web preview uses WebGL2-safe subset; unsupported nodes reported, not dropped silently",
        owner_role: "editor-materials", runbook: "Compile error without node id: capture graph, escalate to render owner",
    },
    WorkstreamEvidence {
        id: "E07", title: "Rig editor", domain: 'E', range_start: 6301,
        outcome: "Skeleton, weights, constraints and IK are inspectable before animation",
        non_goal: "No auto-skinning that silently drops influences", target_user: "character rigger",
        schema: "RigModel v1 (bones, parents, weights, constraints)",
        invariants: &["bone parents acyclic", "weights normalise with influence cap"],
        surface: "Rig panel: bone tree, weight table, constraint list, pose reset",
        a11y: "Bone tree keyboard navigable; weight values numeric; BN bone names preserved", doc: "docs/RIGGING.md",
        tutorial: &["Load demo rig", "inspect a bone chain", "renormalise weights and check sum"],
        web: "Web rig view is inspection-only; pose evaluation shared, editing native-first",
        owner_role: "editor-rig", runbook: "Weight sum drift: export weights, run packInspector rig tests, escalate to rig owner",
    },
    WorkstreamEvidence {
        id: "E08", title: "Asset browser", domain: 'E', range_start: 6351,
        outcome: "Search, preview, import and relink production assets with hash identity",
        non_goal: "No import that copies without recording source and hash", target_user: "producer / animator",
        schema: "AssetItem v1 (id, kind, hash, tags, missing)",
        invariants: &["duplicate hashes group together", "relink candidate scoring is deterministic"],
        surface: "Asset grid/list, kind counts, missing filter, relink dialog",
        a11y: "Grid keyboard navigable; missing state text not icon-only; file sizes localised", doc: "docs/ASSETS.md",
        tutorial: &["Filter missing assets", "relink one by best match", "verify hash group"],
        web: "Web delivery uses manifest hashes (F07); browser import needs File System Access or upload fallback",
        owner_role: "editor-assets", runbook: "Relink mismatch: compare hashes, never force, escalate to asset-pipeline owner",
    },
    WorkstreamEvidence {
        id: "E09", title: "Script IDE", domain: 'E', range_start: 6401,
        outcome: "RMScript editing with diagnostics, completion and navigation in-editor",
        non_goal: "No script execution from the editor surface without capability check", target_user: "technical artist",
        schema: "Diagnostic v1 (span, severity, code, message)",
        invariants: &["diagnostics sort by span then severity", "stale results tagged with source version"],
        surface: "Script panel: editor, diagnostic list, dry-run/run actions",
        a11y: "Diagnostic list keyboard reachable; severity text plus icon; Bangla strings in scripts preserved", doc: "docs/RMSCRIPT.md",
        tutorial: &["Introduce a typo", "jump from diagnostic to span", "dry-run fixed script"],
        web: "Browser demo has no script engine and says so; WASM script surface is F01/F04 scope",
        owner_role: "editor-script", runbook: "Wrong span: capture source+diagnostic, escalate to script owner",
    },
    WorkstreamEvidence {
        id: "E10", title: "Console and debugger", domain: 'E', range_start: 6451,
        outcome: "Script logs and inspection are bounded and safe during a run",
        non_goal: "No unbounded log growth or eval of arbitrary host code", target_user: "technical artist",
        schema: "LogBuffer v1 (bounded ring, level, timestamp)",
        invariants: &["buffer never exceeds cap", "filter never mutates stored entries"],
        surface: "Console panel with level/text filter and bounded scrollback",
        a11y: "Log region aria-live polite for errors only; filter labelled EN/BN", doc: "docs/RMSCRIPT.md",
        tutorial: &["Run script with logs", "filter to errors", "confirm oldest entries evicted at cap"],
        web: "Web console mirrors worker messages; no main-thread eval",
        owner_role: "editor-console", runbook: "Log flood: lower cap, capture level counts, escalate to script owner",
    },
    WorkstreamEvidence {
        id: "E11", title: "Command palette", domain: 'E', range_start: 6501,
        outcome: "Every command is discoverable and keyboard-accessible with conflict-free shortcuts",
        non_goal: "No command reachable only by mouse", target_user: "all editor users",
        schema: "CommandRegistry v1 (id, title, context, shortcut)",
        invariants: &["shortcut conflicts detected per context", "rebind rejects clashes"],
        surface: "Palette overlay with fuzzy ranking, recents, favorites, cheat sheet",
        a11y: "Palette is a labelled listbox; shortcut text readable by screen reader; BN titles searchable", doc: "docs/EDITOR.md",
        tutorial: &["Open palette", "fuzzy-search undo", "rebind a shortcut and trigger a clash rejection"],
        web: "Web palette lists only commands the web session can dispatch; others shown blocked with reason",
        owner_role: "editor-commands", runbook: "Missing command: check PANEL_REGISTRY coverage test, escalate to editor owner",
    },
    WorkstreamEvidence {
        id: "E12", title: "Undo and history", domain: 'E', range_start: 6551,
        outcome: "All mutations are reversible with readable history and checkpoints",
        non_goal: "No undo that restarts jobs or deliveries silently", target_user: "animator",
        schema: "History v1 (entries, cursor, checkpoints, cap)",
        invariants: &["redo tail drops on new edit", "coalescing only inside its window"],
        surface: "History panel with jump-to-entry and checkpoint markers",
        a11y: "History list keyboard operable; undo/redo announced; labels EN/BN", doc: "docs/EDITOR.md",
        tutorial: &["Make three edits", "checkpoint", "undo twice", "jump back to checkpoint"],
        web: "Web session undo mirrors pack state inverses; job control excluded from journal",
        owner_role: "editor-history", runbook: "Undo mismatch: capture entry ids, escalate to session owner; never hand-edit journal",
    },
    WorkstreamEvidence {
        id: "E13", title: "Autosave and recovery", domain: 'E', range_start: 6601,
        outcome: "Crash-safe saves and recovery choices are visible and trustworthy",
        non_goal: "No recovery that overwrites a newer manual save without asking", target_user: "all editor users",
        schema: "RecoveryCandidate v1 (path, hash, dirty, saved-at)",
        invariants: &["ranking is hash match, then dirty, then newest", "decision policy bounded by interval/idle/max-dirty"],
        surface: "Recovery dialog with candidate age and project name; autosave status line",
        a11y: "Dialog focus-trapped with labelled choices; timestamps localised EN/BN", doc: "docs/EDITOR.md",
        tutorial: &["Edit without saving", "simulate recovery list", "choose newest candidate"],
        web: "Browser storage recovery is F08 scope; Tauri file recovery is authoritative",
        owner_role: "editor-recovery", runbook: "Corrupt autosave: preserve file, offer manual save, escalate to session owner",
    },
    WorkstreamEvidence {
        id: "E14", title: "Workspace and layout", domain: 'E', range_start: 6651,
        outcome: "Dockable saved layouts fit animator, rigger and reviewer roles",
        non_goal: "No layout that hides the only path to a destructive confirm", target_user: "all editor users",
        schema: "DockTree v1 (tabs, splits, sizes, active)",
        invariants: &["serialised layout validates shape before apply", "removing a panel keeps tree valid"],
        surface: "Dock areas, tab strips, layout preset menu, responsive panel hiding",
        a11y: "Tab strips use roving tabindex; layout changes announced; RTL mirrors dock order", doc: "docs/EDITOR.md",
        tutorial: &["Switch to review preset", "resize a split", "reload and confirm layout persists"],
        web: "Web layout is single-column fallback below breakpoint; state shape shared",
        owner_role: "editor-layout", runbook: "Layout fails to load: fall back to default preset, keep bad file for diagnosis",
    },
    WorkstreamEvidence {
        id: "E15", title: "Accessibility", domain: 'E', range_start: 6701,
        outcome: "Keyboard, focus, labels, contrast and reduced motion are usable end-to-end",
        non_goal: "No colour-only or hover-only essential information", target_user: "keyboard / screen-reader users",
        schema: "A11yAudit v1 (contrast pairs, focus order, labels)",
        invariants: &["contrast ratios computed per WCAG", "focus order is total and wraps"],
        surface: "Settings: font scale, reduced motion; focus-visible styling everywhere",
        a11y: "This workstream is the a11y contract: labels, focus, contrast, BN/RTL checks in packAccess", doc: "docs/EDITOR.md",
        tutorial: &["Tab through panels", "run label audit", "enable reduced motion and re-check durations"],
        web: "Web controls follow F11 audit; same contrast pairs as native",
        owner_role: "editor-accessibility", runbook: "Audit failure: record pair/control id, block release claim, escalate to editor owner",
    },
    WorkstreamEvidence {
        id: "E16", title: "Localization", domain: 'E', range_start: 6751,
        outcome: "UI, timeline, subtitles and mixed-script text stay correct in Bangla and RTL",
        non_goal: "No hard-coded English in panel chrome", target_user: "Bangla-first creators",
        schema: "Dictionary v1 (key, en, bn, plural forms)",
        invariants: &["missing keys tracked, never blank", "plural category per language rules"],
        surface: "Language toggle EN/BN across panels; subtitle preview with shaping",
        a11y: "Bidi isolation for mixed names; BN digits optional; RTL logical alignment", doc: "docs/SUBTITLES.md",
        tutorial: &["Switch UI to Bangla", "check timeline digits", "preview mixed-script subtitle"],
        web: "Web player captions carry lang/dir attributes (F17)",
        owner_role: "editor-localization", runbook: "Missing key: dictionaryCoverage report, add BN string, never ship key name as text",
    },
    WorkstreamEvidence {
        id: "E17", title: "Collaboration and review", domain: 'E', range_start: 6801,
        outcome: "Comments, approvals, diffs and presence work inside the editor",
        non_goal: "No approval recorded without an identifiable reviewer", target_user: "reviewer / director",
        schema: "ReviewThread v1 (anchor frame/entity, comments, resolved)",
        invariants: &["orphaned anchors detected when entity disappears", "resolved state explicit"],
        surface: "Review panel: threads at frame, resolve/reopen, diff summary",
        a11y: "Threads keyboard navigable; anchor frame announced; BN comments preserved", doc: "docs/COLLABORATION.md",
        tutorial: &["Comment at a frame", "resolve it", "check open/resolved counts"],
        web: "Web review comments use pack_api ReviewThread shape; presence needs live transport",
        owner_role: "editor-collab", runbook: "Orphaned anchor: keep thread visible with warning, escalate to collab owner",
    },
    WorkstreamEvidence {
        id: "E18", title: "Performance and UX", domain: 'E', range_start: 6851,
        outcome: "Editor stays responsive during playback, render and large scenes",
        non_goal: "No quality reduction applied silently to hit frame budget", target_user: "animator on modest hardware",
        schema: "FrameStats v1 (mean, p50, p95, max, over-budget)",
        invariants: &["percentiles from bounded samples", "quality suggestion never auto-applies"],
        surface: "Perf panel: frame stats, quality tier suggestion, cache size",
        a11y: "Stats as text table, not chart-only; BN numerals optional", doc: "docs/VIEWPORT.md",
        tutorial: &["Play demo scene", "read p95", "accept or reject suggested tier explicitly"],
        web: "Web tiers from pack_capability; mobile ceilings F10",
        owner_role: "editor-perf", runbook: "p95 regression: capture scene+stats, compare CI bench, escalate to render owner",
    },
    WorkstreamEvidence {
        id: "E19", title: "Plugin UI", domain: 'E', range_start: 6901,
        outcome: "Extensions add panels and commands without breaking core UI or trust",
        non_goal: "No plugin panel with undeclared capabilities", target_user: "plugin authors / TD",
        schema: "PluginPanelRegistration v1 (kebab id, api version, capabilities)",
        invariants: &["duplicate ids rejected", "capability allowlist enforced at registration"],
        surface: "Plugin panel list with enable/disable dispatch and lifecycle state",
        a11y: "Plugin panels must declare labels; enable state announced; BN plugin names preserved", doc: "docs/PLUGINS.md",
        tutorial: &["Register example panel", "try duplicate id", "disable and re-enable via lifecycle"],
        web: "Web plugins are declarative only; subprocess plugins native-only, stated in UI",
        owner_role: "editor-plugins", runbook: "Lifecycle mismatch: read pack_state plugins map, never infer from enabled boolean, escalate to plugin owner",
    },
    WorkstreamEvidence {
        id: "E20", title: "Editor testing and telemetry", domain: 'E', range_start: 6951,
        outcome: "Critical workflows are testable and observable without content leakage",
        non_goal: "No telemetry containing scene, script or user content", target_user: "maintainers",
        schema: "TelemetryEvent v1 (name, bucketed duration, opt-in)",
        invariants: &["sanitizer strips content keys and paths", "opt-in gate defaults off"],
        surface: "Onboarding tour, telemetry opt-in setting, test-status surface",
        a11y: "Tour keyboard operable and skippable; consent text EN/BN plain language", doc: "docs/CONTRIBUTING.md",
        tutorial: &["Start tour", "skip a step", "resume and check progress"],
        web: "Web telemetry redaction mirrors pack_embed; no transport claimed here",
        owner_role: "editor-testing", runbook: "Leak suspected: disable telemetry, capture event shape only, escalate to trust owner",
    },
    WorkstreamEvidence {
        id: "F01", title: "WASM core", domain: 'F', range_start: 7001,
        outcome: "Engine, script runtime, scene model and math compile to a bounded WASM core",
        non_goal: "No native-only API leaking into the core crate", target_user: "web integrators",
        schema: "WasmMemoryBudget v1 + ABI v2 (rm_alloc/rm_free/rm_call)",
        invariants: &["ABI negotiation picks highest common version", "memory budget caps linear memory"],
        surface: "Browser editor status shows ABI version and memory budget",
        a11y: "Load failure announced as text with fallback instructions EN/BN", doc: "docs/WEB.md",
        tutorial: &["Load web demo", "check ABI version", "evaluate a frame via rm_call"],
        web: "This is the web runtime: zero-import raw ABI, JS host presents draw lists",
        owner_role: "web-core", runbook: "ABI mismatch: capture host/core versions, escalate to web owner; never force-load",
    },
    WorkstreamEvidence {
        id: "F02", title: "WebGPU runtime", domain: 'F', range_start: 7051,
        outcome: "Production rendering in modern browsers with capability-aware features",
        non_goal: "No WebGPU pixel claim without browser proof", target_user: "web viewers",
        schema: "CapabilityProbe v1 + TierDecision (webgpu/webgl2/canvas)",
        invariants: &["tier selection deterministic from probe", "downgrade chain explicit"],
        surface: "Player quality menu reflects detected tier and features",
        a11y: "Tier and fallback announced; controls identical across tiers", doc: "docs/WEB.md",
        tutorial: &["Open player in WebGPU browser", "read tier", "force downgrade and compare"],
        web: "WebGPU first, WebGL2 fallback, Canvas2D last; golden matrix still owed",
        owner_role: "web-render", runbook: "Black canvas: capture probe+tier, fall back a tier, escalate to render owner",
    },
    WorkstreamEvidence {
        id: "F03", title: "WebGL2 fallback", domain: 'F', range_start: 7101,
        outcome: "Lower-tier renderer preserves core scenes on older browsers",
        non_goal: "No silent feature loss versus WebGPU tier", target_user: "viewers on older hardware",
        schema: "FallbackReport v1 (tier, dropped features, quality)",
        invariants: &["downgrade path terminates at a supported tier or typed refusal", "dropped features are listed, never omitted"],
        surface: "Player badge shows WebGL2 tier and reduced features list",
        a11y: "Reduced-feature list is text; captions and controls unaffected", doc: "docs/WEB.md",
        tutorial: &["Disable WebGPU", "reload player", "read fallback feature list"],
        web: "WebGL2/SwiftShader is the CI-proven tier today; real-browser matrix owed",
        owner_role: "web-render", runbook: "Feature missing without report entry: file against matrix, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F04", title: "JS/TS API", domain: 'F', range_start: 7151,
        outcome: "Small stable API loads and controls scenes without exposing internals",
        non_goal: "No unstable internal types in public exports", target_user: "web developers",
        schema: "ApiInventory v1 (name, stability, since, removal)",
        invariants: &["removal only after deprecation window and major bump", "parameters validated"],
        surface: "Embed console example plus typed reference surface",
        a11y: "API errors are structured text; examples keyboard-runnable", doc: "docs/WEB.md",
        tutorial: &["Load scene via API", "seek frame", "read structured error for bad parameter"],
        web: "ES module surface over WASM ABI; TS mirrors in web/src pack-*.ts",
        owner_role: "web-api-team", runbook: "Breaking change request: check ApiStability, escalate to web owner before merge",
    },
    WorkstreamEvidence {
        id: "F05", title: "Embed/player", domain: 'F', range_start: 7201,
        outcome: "Production player with playback, captions, fullscreen and safe embedding",
        non_goal: "No embed that escapes its origin sandbox", target_user: "publishers / viewers",
        schema: "EmbedMessage v1 (origin, nonce, version, command)",
        invariants: &["origin and nonce checked before any command", "version negotiated"],
        surface: "Player controls: play, seek, captions, fullscreen, quality",
        a11y: "Full keyboard map, ARIA labels, caption toggle, reduced-motion autoplay off", doc: "docs/WEB.md",
        tutorial: &["Embed demo in a page", "play with captions", "send a bad-origin message and see refusal"],
        web: "iframe embed with sandbox/allow attributes from pack_embed",
        owner_role: "web-player", runbook: "Embed refusal: capture origin/version, never widen allowlist silently",
    },
    WorkstreamEvidence {
        id: "F06", title: "Browser editor", domain: 'F', range_start: 7251,
        outcome: "Browser editor supports viewport, scene tree, basic editing and review",
        non_goal: "No claim of native-editor parity", target_user: "reviewers / light editors",
        schema: "WebEditorSession v1 (selection, undo stack, dirty)",
        invariants: &["undo/redo symmetric", "selection ids stable across edits"],
        surface: "Browser panels: viewport, outliner, inspector-lite, review",
        a11y: "Same keyboard/focus contract as E15; BN UI strings shared", doc: "docs/WEB.md",
        tutorial: &["Open scene in browser", "select node", "edit, undo, redo"],
        web: "Runs on WASM core; heavy editing routes to native editor, stated in UI",
        owner_role: "web-editor", runbook: "Session divergence: export session JSON, escalate to editor+web owners",
    },
    WorkstreamEvidence {
        id: "F07", title: "Asset delivery", domain: 'F', range_start: 7301,
        outcome: "glTF, textures, audio, fonts and manifests load reliably over HTTP",
        non_goal: "No asset accepted without manifest hash check", target_user: "web viewers / publishers",
        schema: "AssetManifest v1 (entries, hashes, sizes) + range plan",
        invariants: &["manifest delta is exact", "range plan covers total bytes once"],
        surface: "Loading progress with per-asset state and retry action",
        a11y: "Progress announced politely; failure names the asset in text", doc: "docs/WEB.md",
        tutorial: &["Load scene with manifest", "throttle network", "watch range resume"],
        web: "HTTP range streaming with bounded retry/backoff from pack_assets",
        owner_role: "web-assets", runbook: "Hash mismatch: quarantine asset, refetch manifest, escalate to asset owner",
    },
    WorkstreamEvidence {
        id: "F08", title: "Storage and caching", domain: 'F', range_start: 7351,
        outcome: "OPFS/IndexedDB caching is versioned, bounded and invalidated correctly",
        non_goal: "No unbounded cache growth on user devices", target_user: "web viewers",
        schema: "CacheIndex v1 (version, entries, bytes, LRU order)",
        invariants: &["eviction respects byte cap", "version bump invalidates old entries"],
        surface: "Storage panel: usage, quota, clear-cache action",
        a11y: "Usage as text; clear action confirmed and announced", doc: "docs/WEB.md",
        tutorial: &["Load scene twice", "check cache hit", "clear cache and reload"],
        web: "OPFS preferred, IndexedDB fallback, memory last; quota reserve enforced",
        owner_role: "web-storage", runbook: "Quota error: evict LRU, surface storage choice, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F09", title: "Web workers", domain: 'F', range_start: 7401,
        outcome: "Parsing, simulation and rendering prep run off the main thread",
        non_goal: "No worker that can block UI indefinitely without a timeout", target_user: "web developers",
        schema: "WorkerPlan v1 (pool size, queue, transfer rule)",
        invariants: &["queue bounded with priority", "transferables moved not copied where allowed"],
        surface: "Diagnostics panel: worker count, queue depth, failures",
        a11y: "Worker failure surfaced as text status, not frozen UI", doc: "docs/WEB.md",
        tutorial: &["Load large scene", "watch worker queue drain", "kill a worker and see recovery"],
        web: "Worker pool sized from hardware concurrency probe; main-thread fallback stated",
        owner_role: "web-workers", runbook: "Worker hang: capture queue state, restart pool, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F10", title: "Mobile performance", domain: 'F', range_start: 7451,
        outcome: "Mobile quality tiers, memory limits and thermal behaviour are explicit",
        non_goal: "No desktop quality forced onto phones", target_user: "mobile viewers",
        schema: "QualityBudget v1 (tier, pixels, memory, thermal ceiling)",
        invariants: &["adaptive controller only moves one tier per step", "ceilings hard-cap quality"],
        surface: "Quality menu with Auto plus tier names and reasons",
        a11y: "Tier changes announced; touch targets sized; BN labels fit small screens", doc: "docs/WEB.md",
        tutorial: &["Open player on phone viewport", "watch adaptive tier settle", "read reason"],
        web: "Initial quality from probe; thermal/battery/network ceilings in pack_quality",
        owner_role: "web-mobile", runbook: "Thermal throttle report: capture tier trace, escalate to web owner; device matrix owed",
    },
    WorkstreamEvidence {
        id: "F11", title: "Web accessibility", domain: 'F', range_start: 7501,
        outcome: "Player/editor controls are keyboard and screen-reader accessible",
        non_goal: "No canvas-only interaction without a DOM alternative", target_user: "keyboard / screen-reader users",
        schema: "AriaSnapshot v1 (roles, labels, focus order)",
        invariants: &["contrast meets WCAG for control text", "autoplay respects reduced motion"],
        surface: "DOM controls over canvas; caption and transcript affordances",
        a11y: "This is the web a11y contract: keyboard map, ARIA, contrast, BN/RTL", doc: "docs/WEB.md",
        tutorial: &["Tab through player", "operate seek by keyboard", "toggle captions"],
        web: "DOM-first controls; canvas is presentation, not the interface",
        owner_role: "web-accessibility", runbook: "Screen-reader failure: record control+label, block a11y claim, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F12", title: "Security and CSP", domain: 'F', range_start: 7551,
        outcome: "Untrusted scenes, assets, scripts and embeds have explicit trust boundaries",
        non_goal: "No eval or inline script in served player pages", target_user: "publishers / security reviewers",
        schema: "CspPolicy v1 + SceneCapabilities by trust level",
        invariants: &["capabilities derive from trust level only", "CSP audit flags unsafe directives"],
        surface: "Trust badge in player; blocked-capability notice",
        a11y: "Security notices are plain text EN/BN, not icon-only", doc: "docs/WEB.md",
        tutorial: &["Load untrusted scene", "attempt blocked capability", "read refusal"],
        web: "CSP baseline plus sandbox tokens from pack_embed; enforcement in served pages owed",
        owner_role: "web-security", runbook: "CSP violation report: capture directive+origin, escalate to security owner",
    },
    WorkstreamEvidence {
        id: "F13", title: "Three.js migration", domain: 'F', range_start: 7601,
        outcome: "Common Three.js scenes map to RMScript with explicit unsupported reports",
        non_goal: "No silent dropping of unsupported Three.js features", target_user: "Three.js developers",
        schema: "MigrationReport v1 (mapped, approximated, blockers)",
        invariants: &["every source feature classified", "blockers listed before conversion"],
        surface: "Migration panel: report table and converted script preview",
        a11y: "Report is a text table; blocker reasons readable EN/BN", doc: "docs/WEB.md",
        tutorial: &["Convert sample Three.js scene", "read blocker list", "run converted script"],
        web: "Converter output targets WASM player; comparison renders owed",
        owner_role: "web-migration", runbook: "Unclassified feature: add mapping or blocker entry, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F14", title: "React/Vue/Svelte adapters", domain: 'F', range_start: 7651,
        outcome: "Framework wrappers own scene lifecycle without leaks",
        non_goal: "No adapter that leaks canvases or listeners on unmount", target_user: "frontend developers",
        schema: "AdapterLifecycle v1 (mount, update, teardown, leak guard)",
        invariants: &["teardown idempotent", "double-mount in dev mode safe"],
        surface: "Adapter demo pages per framework with mount/unmount toggle",
        a11y: "Adapter forwards player ARIA props; focus restored on unmount", doc: "docs/WEB.md",
        tutorial: &["Mount adapter", "unmount adapter", "remount and confirm single canvas"],
        web: "Thin wrappers over F04 API; framework code stays outside WASM core",
        owner_role: "web-adapters", runbook: "Leak report: count canvases/listeners after unmount, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F15", title: "Real-time interaction", domain: 'F', range_start: 7701,
        outcome: "Picking, input, events and script behaviour run at interactive rates",
        non_goal: "No input path that allocates per pointer event unboundedly", target_user: "interactive viewers",
        schema: "InteractionEvent v1 (pick, pointer coalesced, input edges)",
        invariants: &["pointer events coalesced per frame", "picking uses scene bounds"],
        surface: "Interactive demo scene with hover/selection readout",
        a11y: "Keyboard picking alternative; selection announced; reduced-motion respected", doc: "docs/WEB.md",
        tutorial: &["Hover and click objects", "read pick result", "drive selection by keyboard"],
        web: "Main-thread input, worker-assisted picking for large scenes",
        owner_role: "web-interaction", runbook: "Pick miss: capture ray+scene bounds, escalate to render owner",
    },
    WorkstreamEvidence {
        id: "F16", title: "XR and WebXR", domain: 'F', range_start: 7751,
        outcome: "Optional XR hooks with device capability checks and clear quality tiers",
        non_goal: "No XR claim without headset proof", target_user: "XR experimenters",
        schema: "XrSessionDecision v1 (supported, tier, eye params, bounds)",
        invariants: &["pose lerp/prediction bounded", "session refused with reason when unsupported"],
        surface: "XR entry button only when capability probe passes; limitations text",
        a11y: "Non-XR fallback identical content; motion comfort settings exposed", doc: "docs/WEB.md",
        tutorial: &["Open on non-XR browser", "read refusal reason", "check fallback player"],
        web: "WebXR optional tier; no device claim in this evidence",
        owner_role: "web-xr-team", runbook: "Device issue: capture probe+decision, escalate to web owner; hardware verdict is user's",
    },
    WorkstreamEvidence {
        id: "F17", title: "Web audio/video", domain: 'F', range_start: 7801,
        outcome: "Audio, captions, camera video and synchronised playback in browser",
        non_goal: "No autoplay audio without user gesture", target_user: "viewers / creators",
        schema: "CaptionCue v1 + AvSyncAdvice (drift, correction)",
        invariants: &["caption cues validated non-overlapping", "drift correction bounded"],
        surface: "Player caption track, audio controls, sync status",
        a11y: "Captions with lang/dir, BN shaping; transcript available; volume keyboard control", doc: "docs/AUDIO.md",
        tutorial: &["Play captioned scene", "toggle BN captions", "check drift readout"],
        web: "WebAudio clock master; codec matrix proof owed",
        owner_role: "web-av-team", runbook: "Sync drift: capture drift trace+codec, escalate to audio owner",
    },
    WorkstreamEvidence {
        id: "F18", title: "Live streaming", domain: 'F', range_start: 7851,
        outcome: "Live preview/review streaming with bounded latency and authenticated access",
        non_goal: "No unauthenticated public stream of a private project", target_user: "reviewers / directors",
        schema: "StreamHealth v1 (latency budget, bitrate, access)",
        invariants: &["bitrate adaptation bounded", "access token required before frames flow"],
        surface: "Stream panel: latency, bitrate, viewer access state",
        a11y: "Latency/status as text; captions carried in stream where present", doc: "docs/WEB.md",
        tutorial: &["Start review stream locally", "read latency budget", "revoke access and confirm stop"],
        web: "Transport prototype owed; health/bitrate/access model in pack_xr",
        owner_role: "web-streaming", runbook: "Latency breach: capture health trace, drop bitrate tier, escalate to production owner",
    },
    WorkstreamEvidence {
        id: "F19", title: "Web testing and matrix", domain: 'F', range_start: 7901,
        outcome: "Browser, device and fallback behaviour tested systematically",
        non_goal: "No matrix cell claimed from a model alone", target_user: "maintainers",
        schema: "MatrixCell v1 (browser, tier, status) + fixture hash",
        invariants: &["fixture verdict from hash equality", "matrix gaps computed exactly"],
        surface: "Matrix report surface with gaps highlighted as text",
        a11y: "Report readable as table; status not colour-only", doc: "docs/WEB.md",
        tutorial: &["Run fixture check", "read matrix gaps", "pick a gap to close"],
        web: "Headless Chrome WebGL2 in CI today; device matrix owed",
        owner_role: "web-testing", runbook: "Matrix regression: capture cell+browser version, escalate to web owner",
    },
    WorkstreamEvidence {
        id: "F20", title: "Web deployment and observability", domain: 'F', range_start: 7951,
        outcome: "Static hosting, CDN, manifests, errors and performance are observable",
        non_goal: "No telemetry with scene or user content", target_user: "publishers / maintainers",
        schema: "DeploymentManifest v1 (cache headers, SW lifecycle, error taxonomy)",
        invariants: &["fingerprinted assets immutable-cached", "SW update never strands old page"],
        surface: "Deployment status: version, cache policy, error counts",
        a11y: "Error pages plain text EN/BN with recovery action", doc: "docs/WEB.md",
        tutorial: &["Deploy static bundle", "check cache headers", "trigger SW update flow"],
        web: "Static hosting plus CDN; PWA criteria and offline plan in pack_quality",
        owner_role: "web-deployment", runbook: "Bad deploy: roll back manifest version, purge HTML cache only, escalate to release owner",
    },
];

/// Expected first cell: E01=6001..E20=6951, F01=7001..F20=7951.
pub fn expected_range_start(id: &str) -> Option<u32> {
    let bytes = id.as_bytes();
    if bytes.len() != 3 || !id.is_ascii() {
        return None;
    }
    let n: u32 = id[1..].parse().ok()?;
    if !(1..=20).contains(&n) {
        return None;
    }
    let base = match bytes[0] {
        b'E' => 6001,
        b'F' => 7001,
        _ => return None,
    };
    Some(base + (n - 1) * 50)
}

pub fn evidence_for(id: &str) -> Option<&'static WorkstreamEvidence> {
    WORKSTREAM_EVIDENCE.iter().find(|e| e.id == id)
}

/// RM cell for workstream x dimension number (1..=50), e.g.
/// `cell_for("F20", 50) == Some(8000)`.
pub fn cell_for(id: &str, dimension: u32) -> Option<u32> {
    if !(1..=50).contains(&dimension) {
        return None;
    }
    evidence_for(id).map(|e| e.range_start + dimension - 1)
}

/// Structural audit; empty means the 40x8 grid is complete.
/// Proves nothing about runtime behaviour.
pub fn validate_catalog() -> Vec<String> {
    let mut issues = Vec::new();
    if WORKSTREAM_EVIDENCE.len() != 40 {
        issues.push(format!(
            "catalog has {} entries, expected 40",
            WORKSTREAM_EVIDENCE.len()
        ));
    }
    for (i, e) in WORKSTREAM_EVIDENCE.iter().enumerate() {
        if WORKSTREAM_EVIDENCE[..i].iter().any(|p| p.id == e.id) {
            issues.push(format!("{}: duplicate id", e.id));
        }
        match expected_range_start(e.id) {
            Some(start) if start == e.range_start => {}
            _ => issues.push(format!("{}: bad range_start {}", e.id, e.range_start)),
        }
        if e.id.chars().next() != Some(e.domain) {
            issues.push(format!("{}: domain mismatch", e.id));
        }
        for (field, text) in [
            ("title", e.title),
            ("outcome", e.outcome),
            ("non_goal", e.non_goal),
            ("target_user", e.target_user),
            ("schema", e.schema),
            ("surface", e.surface),
            ("a11y", e.a11y),
            ("doc", e.doc),
            ("web", e.web),
            ("owner_role", e.owner_role),
            ("runbook", e.runbook),
        ] {
            if text.trim().len() < 8 {
                issues.push(format!("{}: {field} missing/thin", e.id));
            }
        }
        if !e.doc.starts_with("docs/") || !e.doc.ends_with(".md") {
            issues.push(format!("{}: doc not docs/*.md", e.id));
        }
        if e.invariants.len() < 2 {
            issues.push(format!("{}: D02 needs >=2 invariants", e.id));
        }
        if e.tutorial.len() < 2 {
            issues.push(format!("{}: D27 needs >=2 steps", e.id));
        }
    }
    for domain in ['E', 'F'] {
        for n in 1..=20 {
            let id = format!("{domain}{n:02}");
            if evidence_for(&id).is_none() {
                issues.push(format!("{id}: missing"));
            }
        }
    }
    issues
}

/// (workstreams, dimensions each, evidence cells described).
/// Evidence cells are described, not closed.
pub fn coverage() -> (usize, usize, usize) {
    (
        WORKSTREAM_EVIDENCE.len(),
        EVIDENCE_DIMENSIONS.len(),
        WORKSTREAM_EVIDENCE.len() * EVIDENCE_DIMENSIONS.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_complete_and_consistent() {
        assert_eq!(validate_catalog(), Vec::<String>::new());
        assert_eq!(coverage(), (40, 8, 320));
    }

    #[test]
    fn cell_math_matches_plan_ranges() {
        assert_eq!(cell_for("E01", 1), Some(6001));
        assert_eq!(cell_for("E01", 6), Some(6006));
        assert_eq!(cell_for("E20", 50), Some(7000));
        assert_eq!(cell_for("F01", 1), Some(7001));
        assert_eq!(cell_for("F20", 50), Some(8000));
        assert_eq!(cell_for("F20", 51), None);
        assert_eq!(cell_for("G01", 1), None);
    }

    #[test]
    fn every_entry_names_doc_owner_and_tutorial() {
        for e in WORKSTREAM_EVIDENCE {
            assert!(e.doc.starts_with("docs/"), "{}", e.id);
            assert!(!e.owner_role.is_empty(), "{}", e.id);
            assert!(e.tutorial.len() >= 2, "{}", e.id);
            assert!(e.invariants.len() >= 2, "{}", e.id);
        }
    }
    #[test]
    fn phase_e_doc_refs_exist_in_tree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for entry in WORKSTREAM_EVIDENCE {
            assert!(root.join(entry.doc).exists(), "{} {}", entry.id, entry.doc);
            assert!(!entry.outcome.is_empty() && !entry.non_goal.is_empty());
            assert!(!entry.schema.is_empty() && !entry.surface.is_empty());
        }
    }
}
