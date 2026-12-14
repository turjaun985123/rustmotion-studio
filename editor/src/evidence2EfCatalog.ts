// Phase F writer 3: domains E+F remaining dimensions +
// D06/D17/D30 surface-wiring descriptors (RM-6001..8000).
// Phase E evidenced D01/D02/D06/D17/D26/D27/D30/D50 and the
// ledger counted only D01/D26/D02(part); D06/D17/D30 counted
// zero (contracts described, surfaces not all wired, no
// screen-reader verdict). This slice: (a) describes the
// other 42 dimensions concretely per workstream, claiming
// only D03/D09/D10/D11/D21 where this code itself is the
// proof; (b) adds executable surface-wiring logic in
// evidence2EfSurface.ts for D06/D17/D30, claimed pending
// integrator mounting + CI green. Pure data/logic, no DOM.

export interface RemainingDimension {
  id: string; name: string; proof: string;
  claimed: boolean; blocker: string;
}
export const REMAINING_DIMENSIONS: readonly RemainingDimension[] = [
  { id: "D03", name: "Stable identity and references", proof: "stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit)", claimed: true, blocker: "" },
  { id: "D04", name: "Command and session API", proof: "typed command/session path named via panelDispatch/pack command refs", claimed: false, blocker: "per-WS command coverage not audited against live registry in this slice" },
  { id: "D05", name: "RMScript API", proof: "script surface named where applicable, capability-gated", claimed: false, blocker: "no per-WS RMScript binding proven; several WS correctly have none" },
  { id: "D07", name: "Agent and MCP tool", proof: "agent/MCP exposure named via panel/session refs", claimed: false, blocker: "tool schema/approval gate per WS not proven here" },
  { id: "D08", name: "Import and export", proof: "format/loss/round-trip path named in refs", claimed: false, blocker: "round-trip fixtures per WS not run" },
  { id: "D09", name: "Validation and preflight", proof: "structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface)", claimed: true, blocker: "" },
  { id: "D10", name: "Error taxonomy", proof: "EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface", claimed: true, blocker: "" },
  { id: "D11", name: "Determinism", proof: "pure sorted logic + FNV-1a descriptor hash, no clock/random/IO", claimed: true, blocker: "" },
  { id: "D12", name: "Performance budget", proof: "budget/ceiling model named in refs", claimed: false, blocker: "model-not-measured; hardware numbers are user's (Phase E ruling)" },
  { id: "D13", name: "Memory budget", proof: "bounded buffer/cache/queue model named in refs", claimed: false, blocker: "no measured allocation profile per WS" },
  { id: "D14", name: "Security and capability", proof: "capability/trust boundary named in refs", claimed: false, blocker: "enforcement proof in served/host surface owed" },
  { id: "D15", name: "Audit and provenance", proof: "provenance fields named (hash/actor/input) where model carries them", claimed: false, blocker: "end-to-end audit trail per WS not proven" },
  { id: "D16", name: "Observability", proof: "status/log/metric surface named", claimed: false, blocker: "live telemetry/dashboard per WS not proven" },
  { id: "D18", name: "Undo and recovery", proof: "inverse/recovery model named in refs", claimed: false, blocker: "crash-safe restoration not exercised per WS" },
  { id: "D19", name: "Collaboration and diff", proof: "diff/thread/merge model named", claimed: false, blocker: "concurrent-edit transport/merge not proven per WS" },
  { id: "D20", name: "Versioning and migration", proof: "versioned model + migration note in Phase E evidence", claimed: false, blocker: "migration fixtures per WS not run" },
  { id: "D21", name: "Unit tests", proof: "vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules", claimed: true, blocker: "" },
  { id: "D22", name: "Integration tests", proof: "integration path named (session/renderer/browser)", claimed: false, blocker: "real-path integration per WS not run here; CI judge" },
  { id: "D23", name: "Golden fixtures", proof: "fixture/hash producer named where applicable", claimed: false, blocker: "goldens not produced/judged per WS (Phase E ruling)" },
  { id: "D24", name: "Fuzz and property tests", proof: "malformed-input cases in unit tests (bad id/lang/tier/env)", claimed: false, blocker: "no fuzz/property run per WS" },
  { id: "D25", name: "CI gate", proof: "existing CI jobs would gate merged modules once declared", claimed: false, blocker: "not green on this branch yet; integrator declares Rust mods" },
  { id: "D28", name: "Template and preset", proof: "preset/template starting point named in refs", claimed: false, blocker: "shipped preset per WS not proven" },
  { id: "D29", name: "CLI surface", proof: "CLI/host-check path named where applicable", claimed: false, blocker: "machine-readable CLI per WS not proven" },
  { id: "D31", name: "Native runtime surface", proof: "Tauri/native behaviour named, hardware assumptions stated", claimed: false, blocker: "real-display verdict is user's" },
  { id: "D32", name: "Distributed worker surface", proof: "chunk/lease/retry model named where applicable", claimed: false, blocker: "worker host execution per WS not proven" },
  { id: "D33", name: "Cache and streaming", proof: "invalidation/eviction/bounded streaming model named", claimed: false, blocker: "real cache/CDN behaviour not proven" },
  { id: "D34", name: "Low-resource fallback", proof: "explicit fallback + quality loss in surface descriptor", claimed: false, blocker: "low-end device proof owed" },
  { id: "D35", name: "Quality tiers", proof: "preview/review/final tier named in descriptor/refs", claimed: false, blocker: "tier pixels not judged per WS" },
  { id: "D36", name: "Opt-in telemetry", proof: "opt-in, content-free event shape named", claimed: false, blocker: "consent UI/transport not proven" },
  { id: "D37", name: "Cost controls", proof: "estimate/budget/cap model named where applicable", claimed: false, blocker: "approval threshold enforcement not proven" },
  { id: "D38", name: "Approval gates", proof: "destructive/expensive/external gate named", claimed: false, blocker: "gate exercised end-to-end per WS not proven" },
  { id: "D39", name: "Backup and recovery", proof: "snapshot/restore/corruption path named", claimed: false, blocker: "restore drill per WS not run" },
  { id: "D40", name: "Concurrency", proof: "ordering/stale-rejection model named", claimed: false, blocker: "concurrent execution proof per WS owed" },
  { id: "D41", name: "Plugin and extension boundary", proof: "capability-scoped hook + compatibility named", claimed: false, blocker: "example plugin/hosting proof owed (E19/F14)" },
  { id: "D42", name: "Interoperability and DCC", proof: "glTF/USD/Blender/web exchange named where applicable", claimed: false, blocker: "converter fixtures/comparison renders owed" },
  { id: "D43", name: "Asset pipeline", proof: "identity/hash/relink/license metadata named", claimed: false, blocker: "pipeline execution per WS not proven" },
  { id: "D44", name: "Data privacy", proof: "minimization/redaction/retention named", claimed: false, blocker: "deletion/retention execution not proven" },
  { id: "D45", name: "API compatibility", proof: "versioned contract + compatibility policy named", claimed: false, blocker: "compat test suite per WS owed" },
  { id: "D46", name: "Deprecation", proof: "warning/migration-window/removal policy named", claimed: false, blocker: "no deprecated surface exercised per WS" },
  { id: "D47", name: "Release gate", proof: "tests/security/docs/migration/rollback checklist named", claimed: false, blocker: "release not cut; gate not run" },
  { id: "D48", name: "Acceptance demo", proof: "end-to-end scenario named in Phase E D27 steps", claimed: false, blocker: "demo not executed/click-tested per WS" },
  { id: "D49", name: "Proof artifact", proof: "manifest/hash/report artifact named", claimed: false, blocker: "signed evidence bundle not produced" },
];
/** Dimensions already evidenced in Phase E (not repeated). */
export const PHASE_E_DIMENSIONS = ["D01","D02","D06","D17","D26","D27","D30","D50"] as const;
/** Surface dims re-evidenced with wiring logic in Phase F. */
export const SURFACE_DIMENSIONS = ["D06","D17","D30"] as const;

export interface WorkstreamRow {
  id: string; title: string; domain: "E" | "F";
  rangeStart: number; subject: string;
  /** D06 panel/component file that mounts this surface. */
  panel: string;
  /** D17 ARIA role for the surface root. */
  role: string;
  /** D17 Bangla label (EN label is title). */
  labelBn: string;
  /** Concrete existing code/doc refs for this workstream. */
  refs: readonly string[];
  /** D30 fallback when web tier/session is insufficient. */
  webFallback: string;
  /** D17 keyboard contract. */
  keyboard: string;
  /** True when the surface mutates project/session state. */
  editable: boolean;
}
export const WORKSTREAM_ROWS: readonly WorkstreamRow[] = [
  { id: "E01", title: "Viewport", domain: "E", rangeStart: 6001, subject: "orbit camera/picking/gizmo", panel: "editor/src/viewportPanel.tsx", role: "region", labelBn: "ভিউপোর্ট", refs: ["editor/src/packViewport.ts", "editor/src/viewport.ts"], webFallback: "readonly WebGL2 preview", keyboard: "arrows orbit, F frame-selected", editable: true },
  { id: "E02", title: "Scene outliner", domain: "E", rangeStart: 6051, subject: "hierarchy flatten/filter/reparent guard", panel: "editor/src/panels.tsx", role: "tree", labelBn: "দৃশ্য তালিকা", refs: ["editor/src/packViewport.ts", "editor/src/scenes.ts"], webFallback: "readonly flattened tree", keyboard: "arrows/Home/End in tree", editable: true },
  { id: "E03", title: "Inspector", domain: "E", rangeStart: 6101, subject: "schema-validated field editing", panel: "editor/src/fields.tsx", role: "form", labelBn: "পরিদর্শক", refs: ["editor/src/packInspector.ts", "editor/src/fields.tsx"], webFallback: "readonly values without session", keyboard: "Tab fields, Enter commits", editable: true },
  { id: "E04", title: "Timeline", domain: "E", rangeStart: 6151, subject: "clips/markers/playhead", panel: "editor/src/panels.tsx", role: "region", labelBn: "টাইমলাইন", refs: ["editor/src/packTimeline.ts", "editor/src/timeline.ts"], webFallback: "seek-only player timeline", keyboard: "arrows nudge, I/O loop range", editable: true },
  { id: "E05", title: "Curve editor", domain: "E", rangeStart: 6201, subject: "key/tangent evaluation", panel: "editor/src/panels.tsx", role: "region", labelBn: "কার্ভ সম্পাদক", refs: ["editor/src/packTimeline.ts", "editor/src/curves.ts"], webFallback: "readonly curve values", keyboard: "Tab channels, arrows move key", editable: true },
  { id: "E06", title: "Material graph", domain: "E", rangeStart: 6251, subject: "typed-port graph validation", panel: "editor/src/panelRender.tsx", role: "region", labelBn: "ম্যাটেরিয়াল গ্রাফ", refs: ["editor/src/packInspector.ts", "editor/src/panelRender.tsx"], webFallback: "WebGL2-safe subset, drops reported", keyboard: "Tab node list alternative", editable: true },
  { id: "E07", title: "Rig editor", domain: "E", rangeStart: 6301, subject: "bone/weight validation", panel: "editor/src/panelRig.tsx", role: "tree", labelBn: "রিগ সম্পাদক", refs: ["editor/src/packInspector.ts", "editor/src/rig.ts"], webFallback: "inspection-only rig view", keyboard: "arrows in bone tree", editable: true },
  { id: "E08", title: "Asset browser", domain: "E", rangeStart: 6351, subject: "asset query/relink scoring", panel: "editor/src/assetsPanel.tsx", role: "grid", labelBn: "সম্পদ ব্রাউজার", refs: ["editor/src/packInspector.ts", "editor/src/assets.ts"], webFallback: "manifest-hash delivery (F07)", keyboard: "arrows in grid, Enter relink", editable: true },
  { id: "E09", title: "Script IDE", domain: "E", rangeStart: 6401, subject: "RMScript diagnostics", panel: "editor/src/panelScript.tsx", role: "region", labelBn: "স্ক্রিপ্ট সম্পাদক", refs: ["editor/src/packInspector.ts", "editor/src/script.ts"], webFallback: "no script engine, stated in UI", keyboard: "F8 next diagnostic", editable: true },
  { id: "E10", title: "Console and debugger", domain: "E", rangeStart: 6451, subject: "bounded log ring/filter", panel: "editor/src/panelScript.tsx", role: "log", labelBn: "কনসোল", refs: ["editor/src/packInspector.ts", "editor/src/panelScript.tsx"], webFallback: "worker-message mirror, no eval", keyboard: "Tab filter, errors aria-live", editable: false },
  { id: "E11", title: "Command palette", domain: "E", rangeStart: 6501, subject: "fuzzy ranking/shortcut conflicts", panel: "editor/src/panels.tsx", role: "listbox", labelBn: "কমান্ড প্যালেট", refs: ["editor/src/packCommands.ts", "editor/src/commands.ts"], webFallback: "only dispatchable commands listed", keyboard: "arrows/Enter/Escape", editable: false },
  { id: "E12", title: "Undo and history", domain: "E", rangeStart: 6551, subject: "history/checkpoints/macros", panel: "editor/src/panels.tsx", role: "list", labelBn: "ইতিহাস", refs: ["editor/src/packCommands.ts", "editor/src/edits.ts"], webFallback: "session inverse mirror, jobs excluded", keyboard: "Ctrl+Z / Ctrl+Shift+Z", editable: true },
  { id: "E13", title: "Autosave and recovery", domain: "E", rangeStart: 6601, subject: "autosave policy/recovery ranking", panel: "editor/src/panels.tsx", role: "dialog", labelBn: "পুনরুদ্ধার", refs: ["editor/src/packLayout.ts", "editor/src/store.ts"], webFallback: "browser storage is F08 scope", keyboard: "focus-trapped dialog choices", editable: false },
  { id: "E14", title: "Workspace and layout", domain: "E", rangeStart: 6651, subject: "dock tree/presets/breakpoints", panel: "editor/src/panels.tsx", role: "region", labelBn: "ওয়ার্কস্পেস", refs: ["editor/src/packLayout.ts", "editor/src/panels.tsx"], webFallback: "single-column below breakpoint", keyboard: "roving tabindex tab strips", editable: true },
  { id: "E15", title: "Accessibility", domain: "E", rangeStart: 6701, subject: "contrast/focus/label audit", panel: "editor/src/panels.tsx", role: "region", labelBn: "অ্যাক্সেসিবিলিটি", refs: ["editor/src/packAccess.ts", "editor/src/i18n.ts"], webFallback: "F11 audit, same contrast pairs", keyboard: "full Tab order, visible focus", editable: false },
  { id: "E16", title: "Localization", domain: "E", rangeStart: 6751, subject: "EN/BN dictionary/RTL/bidi", panel: "editor/src/panels.tsx", role: "region", labelBn: "স্থানীয়করণ", refs: ["editor/src/packAccess.ts", "editor/src/i18n.ts"], webFallback: "caption lang/dir (F17)", keyboard: "language toggle keyboard reachable", editable: false },
  { id: "E17", title: "Collaboration and review", domain: "E", rangeStart: 6801, subject: "review threads/anchors", panel: "editor/src/panels.tsx", role: "list", labelBn: "পর্যালোচনা", refs: ["editor/src/packInspector.ts", "editor/src/collab.ts"], webFallback: "pack_api thread shape, presence needs transport", keyboard: "Tab threads, Enter resolve", editable: true },
  { id: "E18", title: "Performance and UX", domain: "E", rangeStart: 6851, subject: "frame stats/quality suggestion", panel: "editor/src/panelPerf.tsx", role: "table", labelBn: "পারফরম্যান্স", refs: ["editor/src/packLayout.ts", "editor/src/panelPerf.tsx"], webFallback: "pack_capability tiers (F10 ceilings)", keyboard: "stats as text table", editable: false },
  { id: "E19", title: "Plugin UI", domain: "E", rangeStart: 6901, subject: "panel registration/lifecycle", panel: "editor/src/panelPlugin.tsx", role: "list", labelBn: "প্লাগইন", refs: ["editor/src/packLayout.ts", "editor/src/panelPlugin.tsx"], webFallback: "declarative only, subprocess native-only", keyboard: "Tab enable/disable toggles", editable: true },
  { id: "E20", title: "Editor testing and telemetry", domain: "E", rangeStart: 6951, subject: "telemetry sanitizer/onboarding", panel: "editor/src/panels.tsx", role: "region", labelBn: "পরীক্ষা ও টেলিমেট্রি", refs: ["editor/src/packLayout.ts", "editor/src/packAccess.ts"], webFallback: "redaction mirror, no transport claimed", keyboard: "tour keyboard operable/skippable", editable: false },
  { id: "F01", title: "WASM core", domain: "F", rangeStart: 7001, subject: "ABI/memory budget/command gate", panel: "editor/src/panelWeb.tsx", role: "status", labelBn: "WASM কোর", refs: ["crates/rm-web/src/runtime.rs", "crates/rm-web/src/pack_api.rs"], webFallback: "zero-import raw ABI v2 host", keyboard: "status text, fallback instructions", editable: false },
  { id: "F02", title: "WebGPU runtime", domain: "F", rangeStart: 7051, subject: "capability tier/fallback chain", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "WebGPU রানটাইম", refs: ["crates/rm-web/src/pack_capability.rs", "web/src/pack-capability.ts"], webFallback: "WebGPU>WebGL2>Canvas2D, pixels unproven", keyboard: "quality menu keyboard operable", editable: false },
  { id: "F03", title: "WebGL2 fallback", domain: "F", rangeStart: 7101, subject: "downgrade/feature-loss report", panel: "editor/src/panelWeb.tsx", role: "status", labelBn: "WebGL2 ফলব্যাক", refs: ["crates/rm-web/src/pack_capability.rs", "web/src/rustmotion.js"], webFallback: "CI-proven SwiftShader tier, matrix owed", keyboard: "reduced-feature list as text", editable: false },
  { id: "F04", title: "JS/TS API", domain: "F", rangeStart: 7151, subject: "API inventory/parameter validation", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "JS/TS এপিআই", refs: ["crates/rm-web/src/pack_api.rs", "web/src/pack-player.ts"], webFallback: "ES module over WASM ABI", keyboard: "examples keyboard-runnable", editable: false },
  { id: "F05", title: "Embed/player", domain: "F", rangeStart: 7201, subject: "player state/embed protocol/captions", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "প্লেয়ার", refs: ["crates/rm-web/src/pack_player.rs", "crates/rm-web/src/pack_embed.rs"], webFallback: "sandboxed iframe embed", keyboard: "full keyboard map, caption toggle", editable: false },
  { id: "F06", title: "Browser editor", domain: "F", rangeStart: 7251, subject: "web session/selection/undo", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "ব্রাউজার সম্পাদক", refs: ["crates/rm-web/src/pack_player.rs", "web/src/pack-player.ts"], webFallback: "WASM core, heavy editing routes native", keyboard: "E15 keyboard/focus contract", editable: true },
  { id: "F07", title: "Asset delivery", domain: "F", rangeStart: 7301, subject: "manifest delta/range streaming/retry", panel: "editor/src/panelWeb.tsx", role: "progressbar", labelBn: "সম্পদ সরবরাহ", refs: ["crates/rm-web/src/pack_assets.rs", "web/src/pack-player.ts"], webFallback: "HTTP range + bounded retry", keyboard: "progress announced, retry reachable", editable: false },
  { id: "F08", title: "Storage and caching", domain: "F", rangeStart: 7351, subject: "versioned bounded LRU/quota", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "স্টোরেজ ও ক্যাশ", refs: ["crates/rm-web/src/pack_assets.rs", "crates/rm-web/src/pack_quality.rs"], webFallback: "OPFS>IndexedDB>memory", keyboard: "usage text, clear confirmed", editable: true },
  { id: "F09", title: "Web workers", domain: "F", rangeStart: 7401, subject: "worker plan/bounded priority queue", panel: "editor/src/panelWeb.tsx", role: "status", labelBn: "ওয়েব ওয়ার্কার", refs: ["crates/rm-web/src/pack_capability.rs", "web/src/worker.js"], webFallback: "pool from concurrency probe, main-thread fallback", keyboard: "failure as text status", editable: false },
  { id: "F10", title: "Mobile performance", domain: "F", rangeStart: 7451, subject: "adaptive quality/thermal ceilings", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "মোবাইল পারফরম্যান্স", refs: ["crates/rm-web/src/pack_quality.rs", "web/src/pack-capability.ts"], webFallback: "probe initial tier, ceilings hard-cap", keyboard: "tier changes announced", editable: false },
  { id: "F11", title: "Web accessibility", domain: "F", rangeStart: 7501, subject: "keyboard/ARIA/contrast/autoplay", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "ওয়েব অ্যাক্সেসিবিলিটি", refs: ["crates/rm-web/src/pack_player.rs", "editor/src/packAccess.ts"], webFallback: "DOM-first controls over canvas", keyboard: "Tab order, seek by keyboard", editable: false },
  { id: "F12", title: "Security and CSP", domain: "F", rangeStart: 7551, subject: "CSP/sandbox/trust capabilities", panel: "editor/src/panelSecurity.tsx", role: "status", labelBn: "নিরাপত্তা ও CSP", refs: ["crates/rm-web/src/pack_embed.rs", "editor/src/panelSecurity.tsx"], webFallback: "CSP baseline + sandbox tokens, enforcement owed", keyboard: "notices plain text EN/BN", editable: false },
  { id: "F13", title: "Three.js migration", domain: "F", rangeStart: 7601, subject: "migration report/blockers", panel: "editor/src/panelWeb.tsx", role: "table", labelBn: "Three.js মাইগ্রেশন", refs: ["crates/rm-web/src/pack_embed.rs", "docs/WEB.md"], webFallback: "converter targets WASM player", keyboard: "report text table", editable: false },
  { id: "F14", title: "Framework adapters", domain: "F", rangeStart: 7651, subject: "adapter lifecycle/leak guard", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "ফ্রেমওয়ার্ক অ্যাডাপ্টার", refs: ["crates/rm-web/src/pack_player.rs", "web/src/pack-player.ts"], webFallback: "thin wrappers over F04 API", keyboard: "focus restored on unmount", editable: false },
  { id: "F15", title: "Real-time interaction", domain: "F", rangeStart: 7701, subject: "picking/pointer coalescing", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "রিয়েল-টাইম মিথস্ক্রিয়া", refs: ["crates/rm-web/src/pack_player.rs", "web/src/rustmotion.js"], webFallback: "main-thread input, worker picking large scenes", keyboard: "keyboard picking alternative", editable: true },
  { id: "F16", title: "XR and WebXR", domain: "F", rangeStart: 7751, subject: "XR decision/pose/eye/bounds", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "XR ও WebXR", refs: ["crates/rm-web/src/pack_xr.rs", "web/src/pack-xr.ts"], webFallback: "optional tier, no device claim", keyboard: "non-XR fallback identical content", editable: false },
  { id: "F17", title: "Web audio/video", domain: "F", rangeStart: 7801, subject: "caption cues/A/V drift", panel: "editor/src/panelWeb.tsx", role: "region", labelBn: "ওয়েব অডিও/ভিডিও", refs: ["crates/rm-web/src/pack_player.rs", "docs/AUDIO.md"], webFallback: "WebAudio clock master, codec matrix owed", keyboard: "volume/captions keyboard control", editable: false },
  { id: "F18", title: "Live streaming", domain: "F", rangeStart: 7851, subject: "latency/bitrate/access model", panel: "editor/src/panelWeb.tsx", role: "status", labelBn: "লাইভ স্ট্রিমিং", refs: ["crates/rm-web/src/pack_xr.rs", "docs/WEB.md"], webFallback: "transport prototype owed", keyboard: "latency/status as text", editable: false },
  { id: "F19", title: "Web testing and matrix", domain: "F", rangeStart: 7901, subject: "matrix gaps/fixture hash", panel: "editor/src/panelProof.tsx", role: "table", labelBn: "ওয়েব পরীক্ষা", refs: ["crates/rm-web/src/pack_api.rs", "editor/src/panelProof.tsx"], webFallback: "headless Chrome WebGL2 CI, device matrix owed", keyboard: "report table, not colour-only", editable: false },
  { id: "F20", title: "Web deployment and observability", domain: "F", rangeStart: 7951, subject: "cache headers/SW/PWA/telemetry redaction", panel: "editor/src/panelWeb.tsx", role: "status", labelBn: "ওয়েব ডিপ্লয়মেন্ট", refs: ["crates/rm-web/src/pack_quality.rs", "crates/rm-web/src/pack_embed.rs"], webFallback: "static hosting + CDN, offline plan", keyboard: "error pages plain text EN/BN", editable: false },
];

export function rowFor(id: string): WorkstreamRow | undefined {
  return WORKSTREAM_ROWS.find((r) => r.id === id);
}
/** D03: stable cell identity. E01 D03 = RM-6003, F20 D49 = RM-7999. */
export function cellFor(id: string, dim: string): number | null {
  const row = rowFor(id);
  const n = /^D(\d{2})$/.exec(dim);
  if (!row || !n) return null;
  const d = Number(n[1]);
  return d >= 1 && d <= 50 ? row.rangeStart + d - 1 : null;
}
export function expectedRangeStart(id: string): number | null {
  const m = /^([EF])(\d{2})$/.exec(id);
  if (!m) return null;
  const n = Number(m[2]);
  if (n < 1 || n > 20) return null;
  return (m[1] === "E" ? 6001 : 7001) + (n - 1) * 50;
}
/** Claimed remaining-dimension cells (pending CI + wiring). */
export function claimedCells(): { ws: string; dim: string; cell: number }[] {
  const out: { ws: string; dim: string; cell: number }[] = [];
  for (const row of WORKSTREAM_ROWS)
    for (const dim of REMAINING_DIMENSIONS)
      if (dim.claimed) out.push({ ws: row.id, dim: dim.id, cell: cellFor(row.id, dim.id) as number });
  return out;
}
/** D06/D17/D30 wiring cells claimed pending mounting + CI. */
export function surfaceCells(): { ws: string; dim: string; cell: number }[] {
  const out: { ws: string; dim: string; cell: number }[] = [];
  for (const row of WORKSTREAM_ROWS)
    for (const dim of SURFACE_DIMENSIONS)
      out.push({ ws: row.id, dim, cell: cellFor(row.id, dim) as number });
  return out;
}
export function coverage() {
  return {
    workstreams: WORKSTREAM_ROWS.length,
    remainingDimensions: REMAINING_DIMENSIONS.length,
    describedCells: WORKSTREAM_ROWS.length * REMAINING_DIMENSIONS.length,
    claimedRemaining: claimedCells().length,
    claimedSurface: surfaceCells().length,
    notClaimed: WORKSTREAM_ROWS.length * REMAINING_DIMENSIONS.length - claimedCells().length,
  };
}
/** D09/D11: structural audit; deterministic, sorted issues. */
export function auditCatalog(
  rows: readonly WorkstreamRow[] = WORKSTREAM_ROWS,
  dims: readonly RemainingDimension[] = REMAINING_DIMENSIONS,
): string[] {
  const issues: string[] = [];
  const seen = new Set<string>();
  for (const row of rows) {
    if (seen.has(row.id)) issues.push(`duplicate workstream ${row.id}`);
    seen.add(row.id);
    if (expectedRangeStart(row.id) !== row.rangeStart)
      issues.push(`${row.id} rangeStart ${row.rangeStart} != expected`);
    if (row.domain !== row.id[0]) issues.push(`${row.id} domain mismatch`);
    for (const f of ["title","subject","panel","role","labelBn","webFallback","keyboard"] as const)
      if (!row[f].trim()) issues.push(`${row.id} empty ${f}`);
    if (row.refs.length < 2) issues.push(`${row.id} needs >=2 concrete refs`);
    for (const r of row.refs)
      if (!/^(editor|crates|web|docs)\//.test(r)) issues.push(`${row.id} ref not repo-relative: ${r}`);
  }
  if (rows.length !== 40) issues.push(`expected 40 workstreams, got ${rows.length}`);
  const dimIds = new Set(dims.map((d) => d.id));
  if (dims.length !== 42 || dimIds.size !== 42) issues.push("expected 42 unique remaining dimensions");
  for (const d of PHASE_E_DIMENSIONS)
    if (dimIds.has(d)) issues.push(`${d} already evidenced in Phase E, must not repeat`);
  for (let n = 1; n <= 50; n++) {
    const id = `D${String(n).padStart(2, "0")}`;
    if (!dimIds.has(id) && !(PHASE_E_DIMENSIONS as readonly string[]).includes(id))
      issues.push(`dimension ${id} missing from Phase E+F union`);
  }
  for (const d of dims) {
    if (!d.proof.trim()) issues.push(`${d.id} empty proof`);
    if (!d.claimed && !d.blocker.trim()) issues.push(`${d.id} not claimed but no blocker named`);
    if (d.claimed && d.blocker.trim()) issues.push(`${d.id} claimed but blocker present`);
  }
  return issues.sort();
}
/** D11: FNV-1a hash of a row descriptor (stable across runs). */
export function descriptorHash(row: WorkstreamRow): string {
  const s = [row.id,row.title,row.subject,row.panel,row.role,row.refs.join(","),row.webFallback].join("|");
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
  return h.toString(16).padStart(8, "0");
}
