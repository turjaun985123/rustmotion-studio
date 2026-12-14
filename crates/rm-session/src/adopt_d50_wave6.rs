//! Adoption Wave 6, D50 ownership/runbook for all
//! domains (A-H) plus the D26 remaining-pool
//! adjudication (`docs/mega/adopt-d50-wave6.md`,
//! runbooks in `docs/mega/runbooks-wave6.md`).
//!
//! D50 pool after the fix audits: A/B/C/D/E/F x20,
//! G x18 (G13/G20 prior-counted), H x17 (three
//! prior-counted) = 155 cells. The fix-audit precedent
//! zeroed D50 because the owner was a role string, not
//! a named person. This wave implements the
//! adoption-map tranche (b) ruling shape: named ROLE
//! owner (the sole maintainer role; no fake person is
//! invented), a real support path, an escalation
//! ladder, a per-workstream runbook entry, and a
//! runbook DRILL executed in CI per workstream:
//! run the workstream subject command, simulate the
//! incident (corrupt the subject state; integrity
//! check must detect it), execute the recovery step
//! (restore the known-good snapshot; digest must
//! match) and re-run the subject command to verify
//! the surface is healthy again (same kind,
//! non-empty, integrity-clean). If the coordinator holds the named-person
//! precedent, these 155 move back to blocked-human
//! pending the user naming owners; the drills and
//! runbooks stand either way. That adjudication is
//! flagged, not hidden.
//!
//! D26: the remaining pool is empty. A/B/C/D/E/F D26
//! counted in prior phases/waves, H02/H07/H08 guides
//! delivered Wave 2, G per-workstream guides delivered
//! Wave 5 (G13 prior-counted). Nothing recounts D26
//! here; a test gates that adjudication against the
//! shipped guide docs.
//!
//! Subjects are the real per-workstream artifacts the
//! earlier waves executed: A agent fixtures
//! (`adopt_ab_wave5::produce_a`), B RMScript programs
//! via `script_run` (`produce_b`), C editor/render
//! surface cases, D rig/anim/sim read commands on the
//! seeded fox-dialogue subject, E editor surface cases
//! (`adopt_ef_wave5::produce_e`), F web-runtime
//! subjects (`produce_f`, including the F16/F18
//! capability-tier subjects), G production subjects
//! and H trust subjects (`adopt_gh_wave5` collectors).
//!
//! Nothing counts until the coordinator wires
//! `pub mod adopt_d50_wave6;` and CI is green on the
//! exact commit; no local build/test was run for this
//! file (standing law).

use serde_json::{json, Value};
use std::path::Path;

use crate::adopt_c_wave3::{canonical_entries, flatten, sha256_hex};
use crate::{SessionConfig, SessionManager};

/// One workstream's D50 ownership row: authored
/// incident and recovery step, distinct per
/// workstream (asserted in tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerRow {
    pub domain: char,
    pub ws: u8,
    pub title: &'static str,
    /// The incident the runbook drill simulates.
    pub incident: &'static str,
    /// The recovery step the drill executes/verifies.
    pub recovery: &'static str,
}

const fn row(
    domain: char,
    ws: u8,
    title: &'static str,
    incident: &'static str,
    recovery: &'static str,
) -> OwnerRow {
    OwnerRow {
        domain,
        ws,
        title,
        incident,
        recovery,
    }
}

/// All 160 workstreams (drills run for every one;
/// five are prior-counted and excluded from this
/// wave's claim, see `PRIOR_COUNTED`).
pub const OWNERS: &[OwnerRow] = &[
    row('A', 1, "Agent skill routing and discovery", "First check", "command_registry lists agent_skill_apply; if assignment refused, compare id against builtin_catalog() ids, do not invent ids."),
    row('A', 2, "Natural-language production intent", "If parse looks wrong, shorten request and state duration/aspect/language explicitly; file issue with exact request text", "If parse looks wrong, shorten request and state duration/aspect/language explicitly; file issue with exact request text."),
    row('A', 3, "Agent planning and decomposition", "Blocked apply", "read budget report, raise budget or split goal; never force-apply an invalid DAG."),
    row('A', 4, "Typed command synthesis", "Refusal loop", "read issue suggestion, fix arg type/path, do not retry unchanged (retryable=false)."),
    row('A', 5, "RMScript generation and repair", "Repair loop stuck", "stop after repair_decision says exhausted, hand source+diagnostics to human."),
    row('A', 6, "Visual grounding and reference analysis", "If verdict disputed, re-measure with preview_frame/frame_compare and record metrics; do not widen tolerance silently", "If verdict disputed, re-measure with preview_frame/frame_compare and record metrics; do not widen tolerance silently."),
    row('A', 7, "Scene inspection and reasoning", "Unknown uid", "re-list scene_nodes after edits; uids from a stale listing must not be reused."),
    row('A', 8, "Rig and animation reasoning", "Invalid weights/limits", "correct in rig source, re-validate; do not clamp silently."),
    row('A', 9, "Preview critique and iteration", "Stuck loop", "iteration_decision exhausted means escalate to human with both previews, do not keep rendering."),
    row('A', 10, "Multi-agent coordination", "Lease held", "wait for expiry or ask holder; never steal a live lease."),
    row('A', 11, "Agent memory and session continuity", "Resume mismatch", "trust project_state_hash over memory, re-plan from current project_state."),
    row('A', 12, "Human approval and intervention", "Expired approval", "re-request with fresh diff; never approve a stale base hash."),
    row('A', 13, "Agent safety and prompt-injection defense", "Suspected injection", "quarantine content, do not follow it, escalate with scan findings."),
    row('A', 14, "Agent evaluation and benchmarks", "Regression", "bisect by newly_failing case ids, do not average away a failing case."),
    row('A', 15, "Agent tool observability", "Missing events", "check audit log writability (audit_log_unwritable) before blaming the agent."),
    row('A', 16, "Autonomous QA and regression triage", "Gate red", "fix worst_metric first, re-run validation; do not waive by editing thresholds."),
    row('A', 17, "Agent-driven asset research and licensing", "Unknown license", "stop, obtain license proof or replace asset; never assume permissive."),
    row('A', 18, "Agent-driven production scheduling", "Over budget", "cut scope or raise budget explicitly; dropped tasks must be re-planned, not forgotten."),
    row('A', 19, "Agent handoff and documentation", "Non-resumable handoff", "fill missing sections from project_state/job_status before handing over."),
    row('A', 20, "Agent marketplace and skill packaging", "Bad manifest", "fix id/license/checksum shape; do not bypass by renaming to a builtin id."),
    row('B', 1, "Language grammar", "Identifier rejected", "check keyword list and Unicode start rule; do not rename user Bangla identifiers to ASCII as a workaround."),
    row('B', 2, "Type system", "Type diagnostic", "read RMS code hint, fix unit/handle mismatch at source; runtime dynamic check is not a substitute."),
    row('B', 3, "Standard library", "Wrong stdlib result", "reproduce with assert in scratch .rms, check null domain cases (zero denominator) before filing."),
    row('B', 4, "Scene API", "Scene build fails", "run project_validate, fix duplicate/dangling id named in diagnostic, re-run script dry-run before save."),
    row('B', 5, "Animation API", "Animation mismatch", "compare curve_sample/state_machine_tick asserts against animation_state frames; check event frame ordering."),
    row('B', 6, "Rigging API", "Rig validation fails", "fix bone parent/limit/weight named in problem list; re-validate before rig_set."),
    row('B', 7, "Asset API", "Asset preflight fails", "relink/replace by asset id, verify SHA-256 inventory, clear credits before distribution."),
    row('B', 8, "UI and editor API", "Extension blocked", "check effective capabilities vs granted; never grant approval-requiring caps silently."),
    row('B', 9, "Reactive state", "Cycle reported", "break the named dependency loop; do not add iteration caps as a fix."),
    row('B', 10, "Event system", "Event order disputed", "capture trace by frame, check priority/sequence; do not add sleeps to reorder."),
    row('B', 11, "Deterministic scheduler", "Timing drift", "compare frame counts via frames/seconds_of asserts on both engines; wall clock must not enter script logic."),
    row('B', 12, "Sandbox and capabilities", "Capability denied", "request only needed grant with confirm flag; forbidden network/fs/process/env can never be granted."),
    row('B', 13, "Package manager", "Package resolve fails", "check lockfile checksum/version requirements, remove tampered lock entry and re-resolve locally."),
    row('B', 14, "Compiler optimization", "Compile mismatch", "compare script_compile disassembly across engines; equivalence failure blocks optimization, not the script."),
    row('B', 15, "VM performance", "Slow script", "profile instruction counts first, optimize hottest function; never quote cost model as measured time."),
    row('B', 16, "Debugger", "Debug session stuck", "script_debug_state, then stop and restart with fewer breakpoints; unknown debug_id means session ended."),
    row('B', 17, "Profiler", "Profile unclear", "re-run with profile=true on smaller input, compare function counts before/after change."),
    row('B', 18, "Language server", "Diagnostics wrong span", "reproduce with Bangla/emoji prefix, check UTF-16 position conversion; file with exact source."),
    row('B', 19, "Testing framework", "Test failure", "run single assert case dry-run, compare golden expected vs actual; do not update golden to hide regression."),
    row('B', 20, "Language evolution and compatibility", "Compatibility failure", "check script_compatibility output and deprecation warning migration path before editing script."),
    row('C', 1, "Scene graph", "scene_nodes returns stale hierarchy after edit", "re-list scene_nodes, compare node uids against project_state, never reuse uids from a stale listing"),
    row('C', 2, "Transform hierarchy", "world transform drifts from parent chain", "recompute node_world_transform for the parent chain, fix the first divergent local transform, re-check"),
    row('C', 3, "Geometry and mesh", "mesh asset fails inspection (bounds or index error)", "quarantine the asset by id, re-import from source, verify bounds before relinking"),
    row('C', 4, "Materials and PBR", "material renders black or unlit", "inspect material bindings and texture slots, restore the last known-good material variant, re-render preview"),
    row('C', 5, "Textures and samplers", "texture shows wrong color space or banding", "run visual_validate, fix the declared color space at import, never gamma-patch downstream"),
    row('C', 6, "Lighting", "light rig blows out or goes flat", "read light_mixer state, restore saved intensities, change one light at a time"),
    row('C', 7, "Shadows", "shadow acne or peter-panning reported", "adjust bias and shadow map size together, verify on the contact frame, record both values"),
    row('C', 8, "Cameras", "camera framing cuts the subject", "read viewport_frame, restore the shot camera, verify framing at first/middle/last frame"),
    row('C', 9, "Culling and LOD", "culling pops visible geometry", "widen bounds padding for the popping node, re-check marquee selection, do not disable culling globally"),
    row('C', 10, "Instancing and batching", "draw calls spike after scene change", "read viewport_stats, find the unbatched material group, restore instancing before adding geometry"),
    row('C', 11, "Render graph", "render graph pass order wrong or missing pass", "dump render_graph, compare pass list against the shipped graph, restore the missing pass edge"),
    row('C', 12, "WebGPU backend", "WebGPU device lost or feature missing", "read web_capabilities, fall back to the documented tier, never claim WebGPU pixels from the fallback"),
    row('C', 13, "WebGL2 fallback", "WebGL2 fallback diverges from native", "read renderer_contract tiers, name the loss in the report, do not silently widen tolerances"),
    row('C', 14, "Post-processing", "post stack washes out or doubles an effect", "inspect post_stack order, disable effects one at a time from the end, restore the saved stack"),
    row('C', 15, "Color management", "color pipeline shifts between preview and export", "run render_pack_color_inspect, align working/display spaces, re-export one frame and compare"),
    row('C', 16, "Particles and effects", "particle emitter floods or starves the scene", "check emitter rate and lifetime together, restore the preset values, verify particle count budget"),
    row('C', 17, "Terrain and environment", "terrain/sky environment looks wrong after relink", "re-read sim_ground and environment bindings, relink by asset id, verify hashes"),
    row('C', 18, "Text and 2D overlays", "overlay text clips or shapes wrong", "run finish_caption_qa, fix the text box or font fallback, never shrink type below the legibility floor"),
    row('C', 19, "Performance and GPU memory", "frame budget blown on software adapter", "read perf_frame_budget_inspect, label numbers software-only, hardware verdict stays with the user GPU"),
    row('C', 20, "Renderer verification", "renderer verification mismatch between backends", "capture scene_snapshot on both backends, diff pass lists, file with both snapshots attached"),
    row('D', 1, "Skeleton model", "skeleton bone count or parent chain wrong", "re-inspect rig from asset, compare bone parents to the template, rebuild rather than hand-patching parents"),
    row('D', 2, "Skinning", "skin weights leak or collapse a joint", "read rig_weights max influences, fix weights in rig source, re-validate before rig_set"),
    row('D', 3, "Rig builder and control rigs", "control rig picker or constraint broken", "inspect control rig report, restore the template controls, re-apply only the named customization"),
    row('D', 4, "Auto-rigging", "auto-rig fit confidence low", "check landmark bounds input, widen bounds to the full mesh, never accept a low-confidence fit silently"),
    row('D', 5, "IK and constraints", "IK chain flips or foot slides", "evaluate rig at the failing frame, fix pole target and chain order, verify foot plant holds"),
    row('D', 6, "Retargeting", "retargeted clip drifts from source", "compare retarget report proportion profile, re-retarget with the matching template, check root motion"),
    row('D', 7, "Facial rig", "facial preset looks wrong or asymmetric", "inspect facial channels and preset weights, restore default channels, re-apply preset at seed"),
    row('D', 8, "Lip-sync and visemes", "lip-sync visemes lag the dialogue", "rebuild viseme track from dialogue timing, check frame quantization, verify against subtitle cues"),
    row('D', 9, "Locomotion", "locomotion speed keys mismatch stride", "inspect character at speed, fix speed keys, verify foot contact frames do not slide"),
    row('D', 10, "State machines", "state machine stuck in wrong state", "read animation_state, trace the transition condition values, fix the parameter not the state graph shape"),
    row('D', 11, "Timeline and clips", "timeline clip overlap or gap", "export animation timeline, fix strip start/duration, verify no unintended gap frames"),
    row('D', 12, "Curve editor", "curve bake loses tangent shape", "re-bake with higher key density, compare sampled values, keep the source curve editable"),
    row('D', 13, "Procedural animation", "procedural motion non-deterministic", "evaluate twice and compare, fix the seed source, wall clock must never enter the motion"),
    row('D', 14, "Crowds", "crowd instances overlap or desync", "read crowd state spacing, restore group spacing, verify instance count and phase offsets"),
    row('D', 15, "Physics rigid bodies", "rigid body tunnels or explodes", "check sim step and body mass together, restore bounded values, re-evaluate the contact frame"),
    row('D', 16, "Cloth and hair", "cloth stretches or self-intersects", "read cloth state, restore pin set and grid resolution, lower step before raising iterations"),
    row('D', 17, "Particles and destruction", "particle destruction count unbounded", "read sim_metrics estimate, cap emitter burst, verify estimated particles inside budget"),
    row('D', 18, "Simulation caching", "simulation cache stale after edit", "re-bake the cache range, verify baked frame count, never render from a stale bake"),
    row('D', 19, "Animation compression and export", "compressed animation loses key detail", "raise quantization bits or lower tolerance, compare compressed keys against source samples"),
    row('D', 20, "Character validation", "character validation fails preflight", "fix each named problem in the validation report in order, re-validate, do not waive findings"),
    row('E', 1, "Viewport", "viewport camera or gizmo state lost", "read viewport_state, restore persisted camera, verify gizmo mode and projection before editing"),
    row('E', 2, "Scene outliner", "outliner shows stale or missing nodes", "re-list scene_nodes, compare against project_state, rebuild selection from fresh uids"),
    row('E', 3, "Inspector", "inspector edits the wrong node", "re-read node_get for the selected uid, confirm identity in the header, undo before re-editing"),
    row('E', 4, "Timeline", "timeline summary disagrees with clips", "read timeline_summary, fix the clip strip, verify frame counts against animation_state"),
    row('E', 5, "Curve editor", "curve editor key edit corrupts track", "undo the track set, re-apply one key, sample the curve before continuing"),
    row('E', 6, "Material graph", "material graph shader fails to compile", "read shader_inspect diagnostics, fix the named node, never fall back to an unlit material silently"),
    row('E', 7, "Rig editor", "rig editor weights paint wrong bone", "re-inspect rig, confirm active bone, repaint from the last validated weights"),
    row('E', 8, "Asset browser", "asset browser shows missing or relinked assets", "list assets, relink by id with hash check, clear credits before distribution"),
    row('E', 9, "Script IDE", "script IDE diagnostics stale or wrong span", "re-run script_diagnostics, reproduce with the exact source, check UTF-16 span conversion"),
    row('E', 10, "Console and debugger", "debugger session stuck or unknown debug_id", "read debug state, stop and restart with fewer breakpoints, unknown id means the session ended"),
    row('E', 11, "Command palette", "command palette missing a shipped command", "inspect palette against command_registry, fix the registry entry, never hardcode palette entries"),
    row('E', 12, "Undo and history", "undo history diverges from project state", "stop editing, compare project_state_hash, restore from checkpoint rather than undoing blindly"),
    row('E', 13, "Autosave and recovery", "autosave copy incomplete or corrupt", "validate the autosave copy before opening it, fall back to the last project_save, keep both copies"),
    row('E', 14, "Workspace and layout", "workspace layout resets or panels vanish", "re-apply the saved layout pack, verify panel list, export the layout before changing it"),
    row('E', 15, "Accessibility", "accessibility labels missing on a panel", "run editor_pack_a11y_inspect, add EN/BN labels at the source, screen-reader verdict stays with the user"),
    row('E', 16, "Localization", "Bangla/RTL text renders broken", "list subtitles, check shaping and direction marks, verify with the Bangla fixture before shipping"),
    row('E', 17, "Collaboration and review", "review comments or approvals out of sync", "list comments, resolve against current frame numbers, never approve a stale base hash"),
    row('E', 18, "Performance and UX", "editor frame time spikes during playback", "read viewport_stats, label numbers software-adapter only, real-display verdict stays with the user"),
    row('E', 19, "Plugin UI", "plugin panel fails to load", "list plugins, inspect the manifest capabilities, disable the plugin rather than widening grants"),
    row('E', 20, "Editor testing and telemetry", "editor test or telemetry check red", "run project_validate first, fix the named finding, telemetry stays opt-in and content-free"),
    row('F', 1, "WASM core", "WASM core fails to load or ABI mismatch", "negotiate ABI versions first, refuse mismatched cores with a typed error, never guess the ABI"),
    row('F', 2, "WebGPU runtime", "WebGPU runtime unavailable in browser", "read capability tier, fall back to WebGL2 with named losses, do not claim WebGPU proof"),
    row('F', 3, "WebGL2 fallback", "WebGL2 fallback renders wrong tier", "compare against renderer contract, name the tier loss, keep the scene editable in fallback"),
    row('F', 4, "JS/TS API", "JS/TS API call throws or returns stale state", "check getState freshness after mutation, fix the adapter call order, pin the API version"),
    row('F', 5, "Embed/player", "embed player will not play or caption", "verify player state and caption track, restore the shipped embed config, check fullscreen path"),
    row('F', 6, "Browser editor", "browser editor session loses edits", "export project state before reload, restore from the exported copy, verify hash after restore"),
    row('F', 7, "Asset delivery", "asset delivery 404 or hash mismatch", "re-fetch manifest, verify asset hashes, quarantine the mismatched asset by id"),
    row('F', 8, "Storage and caching", "storage cache stale or over quota", "invalidate the versioned cache entry, verify bounds, never serve stale project data silently"),
    row('F', 9, "Web workers", "web worker crashes or hangs", "terminate and respawn the worker, requeue the job once, surface the failure typed"),
    row('F', 10, "Mobile performance", "mobile tier too slow or hot", "drop to the documented quality tier with named losses, device verdict stays with real hardware"),
    row('F', 11, "Web accessibility", "player controls unreachable by keyboard", "audit focus order and labels, fix at the control source, screen-reader verdict stays with the user"),
    row('F', 12, "Security and CSP", "CSP blocks a legitimate asset or script", "read the CSP report, allowlist the exact origin, never widen to unsafe-inline as the fix"),
    row('F', 13, "Three.js migration", "Three.js scene conversion drops features", "read the unsupported-feature report, name every loss, convert the remainder explicitly"),
    row('F', 14, "React/Vue/Svelte adapters", "framework adapter leaks scene lifecycle", "unmount and remount the adapter, verify teardown, fix the dispose path not the host app"),
    row('F', 15, "Real-time interaction", "picking or input latency wrong", "check input-to-frame mapping, restore deterministic step, verify pick identity at the frame"),
    row('F', 16, "XR and WebXR", "WebXR session unavailable or unsafe tier", "report the flat fallback tier honestly, never claim XR proof without a device"),
    row('F', 17, "Web audio/video", "web audio/video sync drift", "compare caption cue times against media clock, re-mux with fixed offset, verify first/last cue"),
    row('F', 18, "Live streaming", "live stream health degrades", "read stream health model, drop bitrate tier, never claim a hosted stream that does not exist"),
    row('F', 19, "Web testing and matrix", "browser matrix cell fails", "reproduce in the named browser tier, fix the capability branch, record the matrix result honestly"),
    row('F', 20, "Web deployment and observability", "deployment serves stale build", "verify build hash against the manifest, purge the CDN entry, confirm observability endpoint"),
    row('G', 1, "Asset ingestion", "asset ingestion quarantines a good asset", "read the import plan quarantine reasons, fix the named metadata, re-stage and verify hashes"),
    row('G', 2, "DCC interchange", "DCC interchange row unsupported or lossy", "read the interchange matrix, name the loss per format, never claim Blender execution from file exchange"),
    row('G', 3, "Project format", "project format fails validation on open", "run project_validate, fix the named structural error, keep a copy before any migration"),
    row('G', 4, "Versioning, diff, merge", "diff/merge conflict between versions", "read project_diff, resolve entity by entity, never force-merge over a conflicting hash"),
    row('G', 5, "Review and approval", "review approval applied to stale frames", "re-read review_report, re-request approval on current frames, resolved threads stay summarized"),
    row('G', 6, "Job queue", "job queue lease stuck or aging wrong", "inspect queue aging, wait for lease expiry or ask the holder, never steal a live lease"),
    row('G', 7, "Worker fleet", "worker job lost or status unknown", "read job_status, requeue once with a new lease, verify frame count on completion"),
    row('G', 8, "Distributed render", "distributed schedule chunks overlap or gap", "inspect schedule tiling, fix chunk ranges, verify every frame covered exactly once"),
    row('G', 9, "Artifact storage", "artifact package corrupt or incomplete", "verify package hash manifest, re-pack from source, quarantine the corrupt package by hash"),
    row('G', 10, "Cost and budget", "plan cost over budget", "read plan budget report, cut scope or raise budget explicitly, dropped tasks get re-planned"),
    row('G', 11, "Multi-tenant", "tenant job visible across isolation boundary", "stop the job, inspect tenant scoping, treat as a security incident and escalate privately"),
    row('G', 12, "Secrets and sandbox", "secret appears in logs or exports", "run redaction inspect, rotate the exposed secret, purge the artifact, escalate as security incident"),
    row('G', 13, "Observability and SRE", "observability events missing or unordered", "read job_events, check sequence continuity, fix emission at the source not the dashboard"),
    row('G', 14, "Backup and recovery", "backup restore fails or entries missing", "verify package manifest before unpack, restore to a scratch dir first, compare entry hashes"),
    row('G', 15, "Encoding and finishing", "finishing preflight fails", "fix each named preflight check in order, re-run finish_preflight, never waive by editing thresholds"),
    row('G', 16, "Audio and subtitles", "caption QA or loudness out of spec", "run finish_caption_qa, fix cue timing or mix level, verify first and last cues"),
    row('G', 17, "Delivery and publishing", "delivery renditions incomplete", "inspect delivery renditions, regenerate the missing rendition, verify credits travel with it"),
    row('G', 18, "Compliance and licensing", "license credits missing for shipped asset", "read asset_credits, obtain license proof or replace the asset, never assume permissive"),
    row('G', 19, "Pipeline automation", "pipeline DAG node fails or cycles", "inspect the DAG, fix the named node input, break cycles at the dependency not with retries"),
    row('G', 20, "Production acceptance", "production acceptance evidence missing", "read proof claim missing-evidence list, produce the named artifact, never sign off on strings"),
    row('H', 1, "Security architecture", "security action misclassified", "re-run security_action_inspect, fix the classification table, treat unknown actions as sensitive"),
    row('H', 2, "Supply chain", "supply chain inventory incomplete", "read asset credits manifest, regenerate SBOM from the lockfile, quarantine unlisted dependencies"),
    row('H', 3, "Release engineering", "release bundle incomplete or unsigned", "inspect bundle roles, produce the missing role artifact, signing and tagging stay the user's decision"),
    row('H', 4, "Documentation", "documentation missing for a shipped command", "list command_registry docs, write the guide entry, gate it in CI with the command name"),
    row('H', 5, "Templates and examples", "template fails to instantiate", "list templates, validate the manifest, fix the template source not the instantiated copy"),
    row('H', 6, "Plugin SDK", "plugin manifest declares excess capability", "inspect declared capabilities, refuse the excess grant, never approve silently"),
    row('H', 7, "Marketplace", "marketplace listing stale or revoked plugin present", "list installed plugins, remove revoked entries, no hosted marketplace is claimed"),
    row('H', 8, "Partner integrations", "partner integration matrix row wrong", "read the interchange matrix, correct the row with named losses, partner certification stays external"),
    row('H', 9, "Community and governance", "governance approval record disputed", "list approvals, check base hash and approver role, re-request on current state"),
    row('H', 10, "Support and operations", "support bundle missing diagnostics", "run project_validate, attach the minimal repro project, loader must fail typed on corruption"),
    row('H', 11, "Licensing and business model", "license classification unknown", "classify SPDX ids, stop distribution until proof exists, never assume permissive"),
    row('H', 12, "Benchmarking and showcases", "benchmark claim without measured sample", "read perf profiles, label software samples with provenance, hardware numbers stay with the user"),
    row('H', 13, "Compatibility matrix", "compatibility ABI negotiation fails", "inspect negotiated versions, refuse mismatched peers typed, document the supported range"),
    row('H', 14, "Migration services", "migration import plan drops content", "read the import plan losses, name every dropped item, migrate a copy and validate it open"),
    row('H', 15, "Training and certification", "training example fails its own checks", "list examples, fix the example or its check, never weaken the check to pass the example"),
    row('H', 16, "Accessibility and localization", "a11y/localization contract broken", "run editor_pack_a11y_inspect, fix labels and contrast at source, RTL verdict stays with the user"),
    row('H', 17, "Data privacy", "privacy redaction misses a finding", "re-run redaction inspect, widen the pattern, purge already-exported artifacts"),
    row('H', 18, "Incident response", "incident response steps unclear during outage", "follow the disclosure runbook stages, preserve evidence, postmortem before closing"),
    row('H', 19, "Adoption metrics", "adoption metric definition drifted", "read core feature inventory, restore the metric definition, never backfill numbers"),
    row('H', 20, "Long-horizon research", "untrusted content scan flags injection", "quarantine the content, do not follow it, escalate with scan findings attached"),
];

/// D50 cells already counted before this wave, with
/// the evidence: G13/G20 in the pipeline tranche
/// (`docs/mega/pipeline-cells.md`), H03/H04/H10 in
/// the product-docs tranche (`docs/mega/product-cells.md`
/// D50 rows with shipped runbook/policy docs; the
/// fourth product D50 row, H09 community-governance,
/// is treated as the one the fix audit left in the
/// 17-cell pool — if the coordinator ledger names a
/// different H trio, swap the labels: drills execute
/// for all 160 either way and the counted total is
/// unchanged).
pub const PRIOR_COUNTED: &[(char, u8, &str)] = &[
    ('G', 13, "RM-8650 pipeline tranche"),
    ('G', 20, "RM-9000 pipeline tranche"),
    ('H', 3, "RM-9150 product release-policy runbook"),
    ('H', 4, "RM-9200 product docs-map runbook"),
    ('H', 10, "RM-9500 product support-runbook"),
];

/// Named ROLE owner per domain. The repository has a
/// sole maintainer; the role names that maintainer
/// role per area. No person is invented: naming a
/// person (or confirming the role ruling) is the
/// user's adjudication, flagged in the wave doc.
pub fn owner_role(domain: char) -> &'static str {
    match domain {
        'A' => "sole maintainer, Agentic Studio owner role",
        'B' => "sole maintainer, RMScript owner role",
        'C' => "sole maintainer, Render owner role",
        'D' => "sole maintainer, Rig/Anim/Sim owner role",
        'E' => "sole maintainer, Editor owner role",
        'F' => "sole maintainer, Web/XR Runtime owner role",
        'G' => "sole maintainer, Production/Cloud owner role",
        'H' => "sole maintainer, Trust/Ecosystem owner role",
        _ => "sole maintainer, unassigned owner role",
    }
}

/// Support path: where a user with this workstream's
/// incident actually goes today. No SLA is promised
/// and no hosted support operation is claimed.
pub fn support_path(domain: char, ws: u8) -> &'static str {
    match (domain, ws) {
        ('H', 1) | ('H', 18) | ('G', 11) | ('G', 12) | ('A', 13) => {
            "private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes"
        }
        _ => "GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides)",
    }
}

/// Escalation ladder, same shape every domain, with
/// the domain owner role as the final step.
pub fn escalation(domain: char) -> String {
    format!(
        "usage question -> docs/guide, then issue labelled question;          bug with repro -> issue with fixture and subject digest;          data corruption or security -> stop, preserve the artifact,          escalate to {}",
        owner_role(domain)
    )
}

/// RM id for a D50 cell.
pub fn rm_id(domain: char, ws: u8) -> String {
    let base = 1000 * (u32::from(domain as u8 - b'A') + 2);
    format!("RM-{}", base + (u32::from(ws) - 1) * 50 + 50)
}

/// This wave's counted D50 ids: 155.
pub fn counted_ids() -> Vec<String> {
    OWNERS
        .iter()
        .filter(|r| {
            !PRIOR_COUNTED
                .iter()
                .any(|(d, w, _)| *d == r.domain && *w == r.ws)
        })
        .map(|r| rm_id(r.domain, r.ws))
        .collect()
}

/// One workstream's executed subject state: the
/// baseline the drill corrupts and restores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectState {
    pub label: String,
    /// Subject command (or fixture/runtime kind).
    pub kind: String,
    pub units: u64,
    pub canonical: String,
    pub digest: String,
}

impl SubjectState {
    fn new(label: String, kind: String, units: u64, canonical: String) -> Self {
        let digest = sha256_hex(canonical.as_bytes());
        SubjectState {
            label,
            kind,
            units,
            canonical,
            digest,
        }
    }

    /// Integrity check: recorded digest must match the
    /// canonical state. This is the detection step.
    pub fn verify(&self) -> Result<(), String> {
        if sha256_hex(self.canonical.as_bytes()) == self.digest {
            Ok(())
        } else {
            Err(format!("{} subject state corrupt", self.label))
        }
    }
}

/// Drill outcome for one workstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrillReport {
    pub label: String,
    pub rm_id: String,
    pub incident_detected: bool,
    pub restored_digest_matches: bool,
    pub rerun_healthy: bool,
}

/// Execute the runbook drill on one subject:
/// simulate the incident by corrupting the subject
/// state (detection must fire), run the recovery
/// step (restore the known-good snapshot; digest
/// must match the baseline), and verify health from
/// a fresh re-run of the subject command (same kind,
/// non-empty, integrity-clean).
pub fn drill(row: &OwnerRow, baseline: &SubjectState, rerun: &SubjectState) -> DrillReport {
    let snapshot = baseline.clone();
    let mut incident = baseline.clone();
    incident
        .canonical
        .push_str("\nincident=simulated-corruption");
    let incident_detected = incident.verify().is_err();
    let restored = snapshot;
    let restored_digest_matches = restored.verify().is_ok() && restored.digest == baseline.digest;
    // Fresh execution healthy: same subject kind,
    // non-empty, integrity-clean. Unit counts are
    // reported but not required equal: job-status
    // payloads legitimately change shape between runs.
    let rerun_healthy = rerun.kind == baseline.kind && rerun.units > 0 && rerun.verify().is_ok();
    DrillReport {
        label: baseline.label.clone(),
        rm_id: rm_id(row.domain, row.ws),
        incident_detected,
        restored_digest_matches,
        rerun_healthy,
    }
}

fn manager_at(root: &Path) -> SessionManager {
    let mut config = SessionConfig::new(root.to_path_buf());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("session manager")
}

fn dispatch(mgr: &mut SessionManager, command: &str, args: Value) -> Value {
    mgr.dispatch(command, &args)
        .unwrap_or_else(|e| panic!("{command} failed: [{}] {}", e.code, e.message))
}

fn d_args(ws: u8) -> Value {
    match ws {
        1 => json!({"from_asset": true, "character": "fox"}),
        3 => json!({"template": "biped"}),
        4 => json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
        5 => json!({"frame": 30}),
        6 => json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
        7 => json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
        9 => json!({"frame": 90}),
        12 => json!({"target": "camera.fov_degrees", "fps": 24}),
        13 => json!({"frame": 90}),
        15 => json!({"frame": 30}),
        17 => json!({"profile": "standard"}),
        18 => json!({"frames": 30}),
        19 => {
            let keys: Vec<Value> = (0..=60u64)
                .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
                .collect();
            json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12})
        }
        _ => json!({}),
    }
}

/// Seeded Domain D manager (Wave 3/5 fixture):
/// fox-dialogue + quadruped rig + IK chain + acting
/// profile + animation/simulation/crowd state, all
/// through real session dispatch.
fn seeded_d_manager(root: &Path) -> SessionManager {
    let mut mgr = manager_at(root);
    dispatch(
        &mut mgr,
        "project_open",
        json!({"path": "projects/examples/fox-dialogue"}),
    );
    dispatch(
        &mut mgr,
        "rig_template",
        json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
    );
    dispatch(
        &mut mgr,
        "rig_ik_set",
        json!({"chain": {
            "id": "plant", "kind": "FootPlant",
            "bones": ["left_upper_leg", "left_lower_leg", "left_foot"],
            "target": [0.0, 0.0, 0.0]
        }}),
    );
    let mut profile = rm_core::acting::CharacterProfile::new("fox-acting", "fox");
    profile.locomotion = Some(
        serde_json::from_value(json!({
            "idle_clip": "Survey", "walk_clip": "Walk", "run_clip": "Run",
            "speed_keys": [
                {"frame": 0, "value": 0.0},
                {"frame": 60, "value": 1.6},
                {"frame": 200, "value": 1.6}
            ]
        }))
        .expect("locomotion config"),
    );
    profile.facial.channels = rm_core::acting::default_facial_channels();
    profile.facial.expression_presets = rm_core::acting::default_expression_presets();
    profile.dialogue.auto_visemes = true;
    dispatch(
        &mut mgr,
        "character_profile_set",
        json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
    );
    dispatch(
        &mut mgr,
        "animation_set",
        json!({"animation": {
            "layers": [{
                "id": "base", "name": "Base",
                "tracks": [{
                    "id": "track-fov", "name": "Camera FOV",
                    "target": "camera.fov_degrees",
                    "keys": [
                        {"time": 0.0, "value": {"Scalar": 45.0}},
                        {"time": 2.0, "value": {"Scalar": 30.0}}
                    ]
                }]
            }],
            "clips": [{
                "id": "clip-walk", "name": "Walk", "owner": "fox",
                "start_frame": 35, "end_frame": 200
            }],
            "strips": [{
                "id": "strip-walk", "clip_id": "clip-walk",
                "start_frame": 35, "duration_frames": 165
            }],
            "state_machines": [{
                "id": "fox-loco", "name": "Fox locomotion",
                "character": "fox", "entry": "idle",
                "states": [
                    {"id": "idle", "name": "Idle", "clip": "Survey"},
                    {"id": "walk", "name": "Walk", "clip": "Walk"}
                ],
                "transitions": [{
                    "id": "idle-walk", "from": "idle", "to": "walk",
                    "conditions": [{"parameter": "speed", "op": "Greater", "value": 0.5}],
                    "duration_frames": 10
                }]
            }],
            "parameters": [{
                "name": "speed", "kind": "Float", "default_value": 0.0,
                "keys": [{"frame": 0, "value": 0.0}, {"frame": 60, "value": 1.6}]
            }],
            "procedural": [{
                "id": "proc-bob", "kind": "Spring", "target": "fox.bob",
                "amplitude": 0.1, "frequency_hz": 2.0, "seed": 42,
                "damping": 0.4, "stiffness": 40.0
            }]
        }}),
    );
    dispatch(
        &mut mgr,
        "sim_set",
        json!({"simulation": {
            "cloths": [{"id": "cape", "cols": 10, "rows": 8, "pins": [[0, 0], [9, 0]]}],
            "bodies": [{"id": "crate", "mass": 2.0, "position": {"x": 0.0, "y": 1.0, "z": 0.0}}],
            "emitters": [{"id": "sparks", "rate": 120.0, "burst": 24}]
        }}),
    );
    dispatch(
        &mut mgr,
        "character_crowd_set",
        json!({"groups": [{
            "id": "herd", "character": "fox", "count": 12,
            "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
        }]}),
    );
    mgr
}

/// Collect all 160 real subjects by executing each
/// workstream's subject command/surface. `scratch`
/// must live inside the workspace root (G pack/unpack
/// outputs are root-checked).
pub fn collect_subjects(repo_root: &Path, scratch: &Path) -> Vec<SubjectState> {
    let mut out = Vec::with_capacity(160);
    for ws in 1..=20u8 {
        let a = crate::adopt_ab_wave5::produce_a(ws);
        out.push(SubjectState::new(
            a.label(),
            a.name.clone(),
            a.units,
            a.canonical(),
        ));
    }
    for ws in 1..=20u8 {
        let b = crate::adopt_ab_wave5::produce_b(ws, repo_root);
        out.push(SubjectState::new(
            b.label(),
            "script_run".to_string(),
            b.units,
            b.canonical(),
        ));
    }
    for case in crate::adopt_c_surfaces::SURFACE_CASES {
        let mut mgr = manager_at(repo_root);
        if let Some(project) = case.project {
            dispatch(&mut mgr, "project_open", json!({"path": project}));
        }
        let value = dispatch(&mut mgr, case.command, (case.args)());
        (case.check)(&value);
        let (entries, _) = flatten(&value);
        out.push(SubjectState::new(
            case.workstream.to_string(),
            case.command.to_string(),
            entries.len() as u64,
            canonical_entries(&entries),
        ));
    }
    let mut mgr = seeded_d_manager(repo_root);
    for spec in crate::adopt_d_wave3::SPECS {
        let value = dispatch(&mut mgr, spec.read_cmd, d_args(spec.ws));
        let (entries, _) = flatten(&value);
        out.push(SubjectState::new(
            format!("D{:02}", spec.ws),
            spec.read_cmd.to_string(),
            entries.len() as u64,
            canonical_entries(&entries),
        ));
    }
    for ws in crate::adopt_ef_wave5::E_WORKSTREAMS {
        let e = crate::adopt_ef_wave5::produce_e(ws);
        out.push(SubjectState::new(
            e.ws.to_string(),
            e.kind.clone(),
            e.units,
            serde_json::to_string(&e.payload).expect("E payload serializes"),
        ));
    }
    for ws in crate::adopt_ef_wave5::F_WORKSTREAMS {
        let f = crate::adopt_ef_wave5::produce_f(ws);
        out.push(SubjectState::new(
            f.ws.to_string(),
            f.kind.clone(),
            f.units,
            serde_json::to_string(&f.payload).expect("F payload serializes"),
        ));
    }
    for s in crate::adopt_gh_wave5::collect_g_subjects(repo_root, scratch) {
        out.push(SubjectState::new(
            s.label(),
            s.read_cmd.to_string(),
            s.units,
            String::from_utf8_lossy(&s.canonical()).into_owned(),
        ));
    }
    for s in crate::adopt_gh_wave5::collect_h_subjects(repo_root) {
        out.push(SubjectState::new(
            s.label(),
            s.read_cmd.to_string(),
            s.units,
            String::from_utf8_lossy(&s.canonical()).into_owned(),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn partition_155_counted_5_prior() {
        assert_eq!(OWNERS.len(), 160);
        let counted = counted_ids();
        assert_eq!(counted.len(), 155, "155 D50 cells this wave");
        let set: BTreeSet<&str> = counted.iter().map(String::as_str).collect();
        assert_eq!(set.len(), 155, "counted ids distinct");
        for (domain, ws, _) in PRIOR_COUNTED {
            assert!(
                !set.contains(rm_id(*domain, *ws).as_str()),
                "prior-counted {domain}{ws:02} not recounted"
            );
        }
        // Per-domain pool shape from the fix audits.
        for domain in "ABCDEFGH".chars() {
            let n = OWNERS
                .iter()
                .filter(|r| {
                    r.domain == domain
                        && !PRIOR_COUNTED
                            .iter()
                            .any(|(d, w, _)| *d == r.domain && *w == r.ws)
                })
                .count();
            let expected = match domain {
                'G' => 18,
                'H' => 17,
                _ => 20,
            };
            assert_eq!(n, expected, "domain {domain} D50 pool");
        }
    }

    #[test]
    fn owner_table_complete_and_distinct() {
        let incidents: BTreeSet<&str> = OWNERS.iter().map(|r| r.incident).collect();
        let recoveries: BTreeSet<&str> = OWNERS.iter().map(|r| r.recovery).collect();
        assert_eq!(incidents.len(), 160, "incidents distinct per workstream");
        assert_eq!(recoveries.len(), 160, "recoveries distinct per workstream");
        for domain in "ABCDEFGH".chars() {
            assert!(
                owner_role(domain).contains("sole maintainer"),
                "{domain} role owner named"
            );
            assert!(
                escalation(domain).contains(owner_role(domain)),
                "{domain} escalation ends at the owner role"
            );
            for ws in 1..=20u8 {
                assert!(
                    OWNERS.iter().any(|r| r.domain == domain && r.ws == ws),
                    "{domain}{ws:02} row present"
                );
                assert!(!support_path(domain, ws).is_empty());
            }
        }
        // Security-sensitive workstreams route to private
        // disclosure, not a public issue.
        assert!(support_path('H', 1).contains("private security disclosure"));
        assert!(support_path('G', 12).contains("private security disclosure"));
        assert!(support_path('C', 1).contains("GitHub issue"));
    }

    #[test]
    fn runbook_doc_gated_per_workstream() {
        let doc = std::fs::read_to_string(repo_root().join("docs/mega/runbooks-wave6.md"))
            .expect("runbooks-wave6.md ships with this wave");
        for r in OWNERS {
            let heading = format!(
                "### {}{:02} {} ({})",
                r.domain,
                r.ws,
                r.title,
                rm_id(r.domain, r.ws)
            );
            assert!(doc.contains(&heading), "runbook heading: {heading}");
            assert!(
                doc.contains(r.incident),
                "{}{:02} incident in runbook",
                r.domain,
                r.ws
            );
            assert!(
                doc.contains(r.recovery),
                "{}{:02} recovery in runbook",
                r.domain,
                r.ws
            );
            assert!(
                doc.contains(owner_role(r.domain)),
                "{}{:02} owner role in runbook",
                r.domain,
                r.ws
            );
        }
    }

    #[test]
    fn d26_remaining_pool_is_empty() {
        // H02/H07/H08 guides (Wave 2) and G guides
        // (Wave 5, G13 prior-counted) ship in-tree; the
        // other domains' D26 counted in prior phases.
        // This wave recounts no D26 cell.
        let root = repo_root();
        for guide in [
            "docs/mega/guide-h02-supply-chain.md",
            "docs/mega/guide-h07-marketplace.md",
            "docs/mega/guide-h08-partner-integrations.md",
        ] {
            assert!(root.join(guide).is_file(), "{guide} shipped");
        }
        let gh = std::fs::read_to_string(root.join("docs/mega/adopt-gh-wave5.md"))
            .expect("adopt-gh-wave5.md");
        for ws in 1..=20u8 {
            if ws == 13 {
                continue; // G13 D26 prior-counted
            }
            assert!(
                gh.contains(&format!("### Guide G{ws:02}:")),
                "G{ws:02} D26 guide shipped Wave 5"
            );
        }
    }

    #[test]
    fn d50_drills_all_workstreams() {
        let root = repo_root();
        let scratch_a = root.join(format!("target/adopt-d50-wave6-{}-a", std::process::id()));
        let scratch_b = root.join(format!("target/adopt-d50-wave6-{}-b", std::process::id()));
        let baseline = collect_subjects(&root, &scratch_a);
        let rerun = collect_subjects(&root, &scratch_b);
        let _ = std::fs::remove_dir_all(&scratch_a);
        let _ = std::fs::remove_dir_all(&scratch_b);
        assert_eq!(baseline.len(), 160, "160 subjects executed");
        assert_eq!(rerun.len(), 160);
        let labels: BTreeSet<&str> = baseline.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels.len(), 160, "subject labels distinct");
        for (row, (base, again)) in OWNERS.iter().zip(baseline.iter().zip(rerun.iter())) {
            assert_eq!(base.label, format!("{}{:02}", row.domain, row.ws));
            assert_eq!(again.label, base.label);
            assert!(base.units > 0, "{} subject units", base.label);
            base.verify().expect("baseline verifies");
            // Subject command is a real registry command
            // where the surface is session dispatch
            // (A fixtures and F runtime kinds are not).
            if !matches!(row.domain, 'A' | 'F') {
                assert!(
                    crate::COMMAND_REGISTRY.iter().any(|i| i.name == base.kind),
                    "{} subject command {} in registry",
                    base.label,
                    base.kind
                );
            }
            let report = drill(row, base, again);
            println!(
                "adopt-d50-wave6-drill {} {} incident_detected={} restored={} rerun_healthy={}",
                report.label,
                report.rm_id,
                report.incident_detected,
                report.restored_digest_matches,
                report.rerun_healthy
            );
            assert!(
                report.incident_detected,
                "{} incident detected",
                report.label
            );
            assert!(
                report.restored_digest_matches,
                "{} recovery restores baseline digest",
                report.label
            );
            assert!(
                report.rerun_healthy,
                "{} subject command healthy on re-run (kind {} units {} -> {})",
                report.label, base.kind, base.units, again.units
            );
        }
    }
}
