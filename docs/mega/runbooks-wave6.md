# Runbooks — Wave 6 D50 ownership (all domains A-H)

Owner is a named ROLE: the sole maintainer role per area (no fake
person; naming a person is the user's adjudication, see
`adopt-d50-wave6.md`). Support path and escalation are stated per
workstream. Each runbook's drill is executed in CI by
`adopt_d50_wave6::drill`: run the subject command, simulate the
incident (corrupt subject state; integrity check must detect it),
execute the recovery step (restore known-good snapshot, digest
must match), re-run the subject command and verify health.
No SLA, hosted support operation, or staffing is claimed.

## Domain A — Agentic Studio

Owner role: sole maintainer, Agentic Studio owner role.

### A01 Agent skill routing and discovery (RM-2050)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: First check.
- Recovery: command_registry lists agent_skill_apply; if assignment refused, compare id against builtin_catalog() ids, do not invent ids..

### A02 Natural-language production intent (RM-2100)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: If parse looks wrong, shorten request and state duration/aspect/language explicitly; file issue with exact request text.
- Recovery: If parse looks wrong, shorten request and state duration/aspect/language explicitly; file issue with exact request text..

### A03 Agent planning and decomposition (RM-2150)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Blocked apply.
- Recovery: read budget report, raise budget or split goal; never force-apply an invalid DAG..

### A04 Typed command synthesis (RM-2200)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Refusal loop.
- Recovery: read issue suggestion, fix arg type/path, do not retry unchanged (retryable=false)..

### A05 RMScript generation and repair (RM-2250)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Repair loop stuck.
- Recovery: stop after repair_decision says exhausted, hand source+diagnostics to human..

### A06 Visual grounding and reference analysis (RM-2300)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: If verdict disputed, re-measure with preview_frame/frame_compare and record metrics; do not widen tolerance silently.
- Recovery: If verdict disputed, re-measure with preview_frame/frame_compare and record metrics; do not widen tolerance silently..

### A07 Scene inspection and reasoning (RM-2350)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Unknown uid.
- Recovery: re-list scene_nodes after edits; uids from a stale listing must not be reused..

### A08 Rig and animation reasoning (RM-2400)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Invalid weights/limits.
- Recovery: correct in rig source, re-validate; do not clamp silently..

### A09 Preview critique and iteration (RM-2450)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Stuck loop.
- Recovery: iteration_decision exhausted means escalate to human with both previews, do not keep rendering..

### A10 Multi-agent coordination (RM-2500)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Lease held.
- Recovery: wait for expiry or ask holder; never steal a live lease..

### A11 Agent memory and session continuity (RM-2550)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Resume mismatch.
- Recovery: trust project_state_hash over memory, re-plan from current project_state..

### A12 Human approval and intervention (RM-2600)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Expired approval.
- Recovery: re-request with fresh diff; never approve a stale base hash..

### A13 Agent safety and prompt-injection defense (RM-2650)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes.
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Suspected injection.
- Recovery: quarantine content, do not follow it, escalate with scan findings..

### A14 Agent evaluation and benchmarks (RM-2700)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Regression.
- Recovery: bisect by newly_failing case ids, do not average away a failing case..

### A15 Agent tool observability (RM-2750)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Missing events.
- Recovery: check audit log writability (audit_log_unwritable) before blaming the agent..

### A16 Autonomous QA and regression triage (RM-2800)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Gate red.
- Recovery: fix worst_metric first, re-run validation; do not waive by editing thresholds..

### A17 Agent-driven asset research and licensing (RM-2850)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Unknown license.
- Recovery: stop, obtain license proof or replace asset; never assume permissive..

### A18 Agent-driven production scheduling (RM-2900)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Over budget.
- Recovery: cut scope or raise budget explicitly; dropped tasks must be re-planned, not forgotten..

### A19 Agent handoff and documentation (RM-2950)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Non-resumable handoff.
- Recovery: fill missing sections from project_state/job_status before handing over..

### A20 Agent marketplace and skill packaging (RM-3000)

- Owner: sole maintainer, Agentic Studio owner role.
- Subject command: `write_a subject fixture (agent logic)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Agentic Studio owner role.
- Incident: Bad manifest.
- Recovery: fix id/license/checksum shape; do not bypass by renaming to a builtin id..

## Domain B — RMScript

Owner role: sole maintainer, RMScript owner role.

### B01 Language grammar (RM-3050)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Identifier rejected.
- Recovery: check keyword list and Unicode start rule; do not rename user Bangla identifiers to ASCII as a workaround..

### B02 Type system (RM-3100)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Type diagnostic.
- Recovery: read RMS code hint, fix unit/handle mismatch at source; runtime dynamic check is not a substitute..

### B03 Standard library (RM-3150)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Wrong stdlib result.
- Recovery: reproduce with assert in scratch .rms, check null domain cases (zero denominator) before filing..

### B04 Scene API (RM-3200)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Scene build fails.
- Recovery: run project_validate, fix duplicate/dangling id named in diagnostic, re-run script dry-run before save..

### B05 Animation API (RM-3250)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Animation mismatch.
- Recovery: compare curve_sample/state_machine_tick asserts against animation_state frames; check event frame ordering..

### B06 Rigging API (RM-3300)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Rig validation fails.
- Recovery: fix bone parent/limit/weight named in problem list; re-validate before rig_set..

### B07 Asset API (RM-3350)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Asset preflight fails.
- Recovery: relink/replace by asset id, verify SHA-256 inventory, clear credits before distribution..

### B08 UI and editor API (RM-3400)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Extension blocked.
- Recovery: check effective capabilities vs granted; never grant approval-requiring caps silently..

### B09 Reactive state (RM-3450)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Cycle reported.
- Recovery: break the named dependency loop; do not add iteration caps as a fix..

### B10 Event system (RM-3500)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Event order disputed.
- Recovery: capture trace by frame, check priority/sequence; do not add sleeps to reorder..

### B11 Deterministic scheduler (RM-3550)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Timing drift.
- Recovery: compare frame counts via frames/seconds_of asserts on both engines; wall clock must not enter script logic..

### B12 Sandbox and capabilities (RM-3600)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Capability denied.
- Recovery: request only needed grant with confirm flag; forbidden network/fs/process/env can never be granted..

### B13 Package manager (RM-3650)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Package resolve fails.
- Recovery: check lockfile checksum/version requirements, remove tampered lock entry and re-resolve locally..

### B14 Compiler optimization (RM-3700)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Compile mismatch.
- Recovery: compare script_compile disassembly across engines; equivalence failure blocks optimization, not the script..

### B15 VM performance (RM-3750)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Slow script.
- Recovery: profile instruction counts first, optimize hottest function; never quote cost model as measured time..

### B16 Debugger (RM-3800)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Debug session stuck.
- Recovery: script_debug_state, then stop and restart with fewer breakpoints; unknown debug_id means session ended..

### B17 Profiler (RM-3850)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Profile unclear.
- Recovery: re-run with profile=true on smaller input, compare function counts before/after change..

### B18 Language server (RM-3900)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Diagnostics wrong span.
- Recovery: reproduce with Bangla/emoji prefix, check UTF-16 position conversion; file with exact source..

### B19 Testing framework (RM-3950)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Test failure.
- Recovery: run single assert case dry-run, compare golden expected vs actual; do not update golden to hide regression..

### B20 Language evolution and compatibility (RM-4000)

- Owner: sole maintainer, RMScript owner role.
- Subject command: `script_run`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, RMScript owner role.
- Incident: Compatibility failure.
- Recovery: check script_compatibility output and deprecation warning migration path before editing script..

## Domain C — Render

Owner role: sole maintainer, Render owner role.

### C01 Scene graph (RM-4050)

- Owner: sole maintainer, Render owner role.
- Subject command: `scene_nodes`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: scene_nodes returns stale hierarchy after edit.
- Recovery: re-list scene_nodes, compare node uids against project_state, never reuse uids from a stale listing.

### C02 Transform hierarchy (RM-4100)

- Owner: sole maintainer, Render owner role.
- Subject command: `node_world_transform`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: world transform drifts from parent chain.
- Recovery: recompute node_world_transform for the parent chain, fix the first divergent local transform, re-check.

### C03 Geometry and mesh (RM-4150)

- Owner: sole maintainer, Render owner role.
- Subject command: `asset_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: mesh asset fails inspection (bounds or index error).
- Recovery: quarantine the asset by id, re-import from source, verify bounds before relinking.

### C04 Materials and PBR (RM-4200)

- Owner: sole maintainer, Render owner role.
- Subject command: `material_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: material renders black or unlit.
- Recovery: inspect material bindings and texture slots, restore the last known-good material variant, re-render preview.

### C05 Textures and samplers (RM-4250)

- Owner: sole maintainer, Render owner role.
- Subject command: `visual_validate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: texture shows wrong color space or banding.
- Recovery: run visual_validate, fix the declared color space at import, never gamma-patch downstream.

### C06 Lighting (RM-4300)

- Owner: sole maintainer, Render owner role.
- Subject command: `light_mixer`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: light rig blows out or goes flat.
- Recovery: read light_mixer state, restore saved intensities, change one light at a time.

### C07 Shadows (RM-4350)

- Owner: sole maintainer, Render owner role.
- Subject command: `light_mixer_set`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: shadow acne or peter-panning reported.
- Recovery: adjust bias and shadow map size together, verify on the contact frame, record both values.

### C08 Cameras (RM-4400)

- Owner: sole maintainer, Render owner role.
- Subject command: `viewport_frame`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: camera framing cuts the subject.
- Recovery: read viewport_frame, restore the shot camera, verify framing at first/middle/last frame.

### C09 Culling and LOD (RM-4450)

- Owner: sole maintainer, Render owner role.
- Subject command: `viewport_marquee`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: culling pops visible geometry.
- Recovery: widen bounds padding for the popping node, re-check marquee selection, do not disable culling globally.

### C10 Instancing and batching (RM-4500)

- Owner: sole maintainer, Render owner role.
- Subject command: `viewport_stats`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: draw calls spike after scene change.
- Recovery: read viewport_stats, find the unbatched material group, restore instancing before adding geometry.

### C11 Render graph (RM-4550)

- Owner: sole maintainer, Render owner role.
- Subject command: `render_graph`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: render graph pass order wrong or missing pass.
- Recovery: dump render_graph, compare pass list against the shipped graph, restore the missing pass edge.

### C12 WebGPU backend (RM-4600)

- Owner: sole maintainer, Render owner role.
- Subject command: `web_capabilities`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: WebGPU device lost or feature missing.
- Recovery: read web_capabilities, fall back to the documented tier, never claim WebGPU pixels from the fallback.

### C13 WebGL2 fallback (RM-4650)

- Owner: sole maintainer, Render owner role.
- Subject command: `renderer_contract`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: WebGL2 fallback diverges from native.
- Recovery: read renderer_contract tiers, name the loss in the report, do not silently widen tolerances.

### C14 Post-processing (RM-4700)

- Owner: sole maintainer, Render owner role.
- Subject command: `post_stack_set`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: post stack washes out or doubles an effect.
- Recovery: inspect post_stack order, disable effects one at a time from the end, restore the saved stack.

### C15 Color management (RM-4750)

- Owner: sole maintainer, Render owner role.
- Subject command: `render_pack_color_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: color pipeline shifts between preview and export.
- Recovery: run render_pack_color_inspect, align working/display spaces, re-export one frame and compare.

### C16 Particles and effects (RM-4800)

- Owner: sole maintainer, Render owner role.
- Subject command: `sim_emitter_set`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: particle emitter floods or starves the scene.
- Recovery: check emitter rate and lifetime together, restore the preset values, verify particle count budget.

### C17 Terrain and environment (RM-4850)

- Owner: sole maintainer, Render owner role.
- Subject command: `sim_ground`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: terrain/sky environment looks wrong after relink.
- Recovery: re-read sim_ground and environment bindings, relink by asset id, verify hashes.

### C18 Text and 2D overlays (RM-4900)

- Owner: sole maintainer, Render owner role.
- Subject command: `finish_caption_qa`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: overlay text clips or shapes wrong.
- Recovery: run finish_caption_qa, fix the text box or font fallback, never shrink type below the legibility floor.

### C19 Performance and GPU memory (RM-4950)

- Owner: sole maintainer, Render owner role.
- Subject command: `perf_frame_budget_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: frame budget blown on software adapter.
- Recovery: read perf_frame_budget_inspect, label numbers software-only, hardware verdict stays with the user GPU.

### C20 Renderer verification (RM-5000)

- Owner: sole maintainer, Render owner role.
- Subject command: `scene_snapshot`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Render owner role.
- Incident: renderer verification mismatch between backends.
- Recovery: capture scene_snapshot on both backends, diff pass lists, file with both snapshots attached.

## Domain D — Rig/Anim/Sim

Owner role: sole maintainer, Rig/Anim/Sim owner role.

### D01 Skeleton model (RM-5050)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: skeleton bone count or parent chain wrong.
- Recovery: re-inspect rig from asset, compare bone parents to the template, rebuild rather than hand-patching parents.

### D02 Skinning (RM-5100)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_weights`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: skin weights leak or collapse a joint.
- Recovery: read rig_weights max influences, fix weights in rig source, re-validate before rig_set.

### D03 Rig builder and control rigs (RM-5150)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_pack_control_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: control rig picker or constraint broken.
- Recovery: inspect control rig report, restore the template controls, re-apply only the named customization.

### D04 Auto-rigging (RM-5200)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_auto`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: auto-rig fit confidence low.
- Recovery: check landmark bounds input, widen bounds to the full mesh, never accept a low-confidence fit silently.

### D05 IK and constraints (RM-5250)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_evaluate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: IK chain flips or foot slides.
- Recovery: evaluate rig at the failing frame, fix pole target and chain order, verify foot plant holds.

### D06 Retargeting (RM-5300)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_retarget`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: retargeted clip drifts from source.
- Recovery: compare retarget report proportion profile, re-retarget with the matching template, check root motion.

### D07 Facial rig (RM-5350)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `rig_pack_facial_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: facial preset looks wrong or asymmetric.
- Recovery: inspect facial channels and preset weights, restore default channels, re-apply preset at seed.

### D08 Lip-sync and visemes (RM-5400)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `character_lipsync`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: lip-sync visemes lag the dialogue.
- Recovery: rebuild viseme track from dialogue timing, check frame quantization, verify against subtitle cues.

### D09 Locomotion (RM-5450)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `character_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: locomotion speed keys mismatch stride.
- Recovery: inspect character at speed, fix speed keys, verify foot contact frames do not slide.

### D10 State machines (RM-5500)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `animation_state`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: state machine stuck in wrong state.
- Recovery: read animation_state, trace the transition condition values, fix the parameter not the state graph shape.

### D11 Timeline and clips (RM-5550)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `animation_export`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: timeline clip overlap or gap.
- Recovery: export animation timeline, fix strip start/duration, verify no unintended gap frames.

### D12 Curve editor (RM-5600)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `animation_bake`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: curve bake loses tangent shape.
- Recovery: re-bake with higher key density, compare sampled values, keep the source curve editable.

### D13 Procedural animation (RM-5650)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `animation_evaluate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: procedural motion non-deterministic.
- Recovery: evaluate twice and compare, fix the seed source, wall clock must never enter the motion.

### D14 Crowds (RM-5700)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `character_state`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: crowd instances overlap or desync.
- Recovery: read crowd state spacing, restore group spacing, verify instance count and phase offsets.

### D15 Physics rigid bodies (RM-5750)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `sim_evaluate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: rigid body tunnels or explodes.
- Recovery: check sim step and body mass together, restore bounded values, re-evaluate the contact frame.

### D16 Cloth and hair (RM-5800)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `sim_state`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: cloth stretches or self-intersects.
- Recovery: read cloth state, restore pin set and grid resolution, lower step before raising iterations.

### D17 Particles and destruction (RM-5850)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `sim_metrics`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: particle destruction count unbounded.
- Recovery: read sim_metrics estimate, cap emitter burst, verify estimated particles inside budget.

### D18 Simulation caching (RM-5900)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `sim_bake`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: simulation cache stale after edit.
- Recovery: re-bake the cache range, verify baked frame count, never render from a stale bake.

### D19 Animation compression and export (RM-5950)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `character_compress`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: compressed animation loses key detail.
- Recovery: raise quantization bits or lower tolerance, compare compressed keys against source samples.

### D20 Character validation (RM-6000)

- Owner: sole maintainer, Rig/Anim/Sim owner role.
- Subject command: `character_validate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Rig/Anim/Sim owner role.
- Incident: character validation fails preflight.
- Recovery: fix each named problem in the validation report in order, re-validate, do not waive findings.

## Domain E — Editor

Owner role: sole maintainer, Editor owner role.

### E01 Viewport (RM-6050)

- Owner: sole maintainer, Editor owner role.
- Subject command: `viewport_state`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: viewport camera or gizmo state lost.
- Recovery: read viewport_state, restore persisted camera, verify gizmo mode and projection before editing.

### E02 Scene outliner (RM-6100)

- Owner: sole maintainer, Editor owner role.
- Subject command: `scene_nodes`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: outliner shows stale or missing nodes.
- Recovery: re-list scene_nodes, compare against project_state, rebuild selection from fresh uids.

### E03 Inspector (RM-6150)

- Owner: sole maintainer, Editor owner role.
- Subject command: `node_get`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: inspector edits the wrong node.
- Recovery: re-read node_get for the selected uid, confirm identity in the header, undo before re-editing.

### E04 Timeline (RM-6200)

- Owner: sole maintainer, Editor owner role.
- Subject command: `timeline_summary`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: timeline summary disagrees with clips.
- Recovery: read timeline_summary, fix the clip strip, verify frame counts against animation_state.

### E05 Curve editor (RM-6250)

- Owner: sole maintainer, Editor owner role.
- Subject command: `animation_track_set`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: curve editor key edit corrupts track.
- Recovery: undo the track set, re-apply one key, sample the curve before continuing.

### E06 Material graph (RM-6300)

- Owner: sole maintainer, Editor owner role.
- Subject command: `shader_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: material graph shader fails to compile.
- Recovery: read shader_inspect diagnostics, fix the named node, never fall back to an unlit material silently.

### E07 Rig editor (RM-6350)

- Owner: sole maintainer, Editor owner role.
- Subject command: `rig_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: rig editor weights paint wrong bone.
- Recovery: re-inspect rig, confirm active bone, repaint from the last validated weights.

### E08 Asset browser (RM-6400)

- Owner: sole maintainer, Editor owner role.
- Subject command: `asset_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: asset browser shows missing or relinked assets.
- Recovery: list assets, relink by id with hash check, clear credits before distribution.

### E09 Script IDE (RM-6450)

- Owner: sole maintainer, Editor owner role.
- Subject command: `script_diagnostics`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: script IDE diagnostics stale or wrong span.
- Recovery: re-run script_diagnostics, reproduce with the exact source, check UTF-16 span conversion.

### E10 Console and debugger (RM-6500)

- Owner: sole maintainer, Editor owner role.
- Subject command: `script_debug_start`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: debugger session stuck or unknown debug_id.
- Recovery: read debug state, stop and restart with fewer breakpoints, unknown id means the session ended.

### E11 Command palette (RM-6550)

- Owner: sole maintainer, Editor owner role.
- Subject command: `editor_pack_palette_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: command palette missing a shipped command.
- Recovery: inspect palette against command_registry, fix the registry entry, never hardcode palette entries.

### E12 Undo and history (RM-6600)

- Owner: sole maintainer, Editor owner role.
- Subject command: `undo`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: undo history diverges from project state.
- Recovery: stop editing, compare project_state_hash, restore from checkpoint rather than undoing blindly.

### E13 Autosave and recovery (RM-6650)

- Owner: sole maintainer, Editor owner role.
- Subject command: `project_save_as`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: autosave copy incomplete or corrupt.
- Recovery: validate the autosave copy before opening it, fall back to the last project_save, keep both copies.

### E14 Workspace and layout (RM-6700)

- Owner: sole maintainer, Editor owner role.
- Subject command: `editor_pack_layout_apply`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: workspace layout resets or panels vanish.
- Recovery: re-apply the saved layout pack, verify panel list, export the layout before changing it.

### E15 Accessibility (RM-6750)

- Owner: sole maintainer, Editor owner role.
- Subject command: `editor_pack_a11y_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: accessibility labels missing on a panel.
- Recovery: run editor_pack_a11y_inspect, add EN/BN labels at the source, screen-reader verdict stays with the user.

### E16 Localization (RM-6800)

- Owner: sole maintainer, Editor owner role.
- Subject command: `subtitles_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: Bangla/RTL text renders broken.
- Recovery: list subtitles, check shaping and direction marks, verify with the Bangla fixture before shipping.

### E17 Collaboration and review (RM-6850)

- Owner: sole maintainer, Editor owner role.
- Subject command: `comments_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: review comments or approvals out of sync.
- Recovery: list comments, resolve against current frame numbers, never approve a stale base hash.

### E18 Performance and UX (RM-6900)

- Owner: sole maintainer, Editor owner role.
- Subject command: `viewport_stats`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: editor frame time spikes during playback.
- Recovery: read viewport_stats, label numbers software-adapter only, real-display verdict stays with the user.

### E19 Plugin UI (RM-6950)

- Owner: sole maintainer, Editor owner role.
- Subject command: `plugins_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: plugin panel fails to load.
- Recovery: list plugins, inspect the manifest capabilities, disable the plugin rather than widening grants.

### E20 Editor testing and telemetry (RM-7000)

- Owner: sole maintainer, Editor owner role.
- Subject command: `project_validate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Editor owner role.
- Incident: editor test or telemetry check red.
- Recovery: run project_validate first, fix the named finding, telemetry stays opt-in and content-free.

## Domain F — Web/XR Runtime

Owner role: sole maintainer, Web/XR Runtime owner role.

### F01 WASM core (RM-7050)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: WASM core fails to load or ABI mismatch.
- Recovery: negotiate ABI versions first, refuse mismatched cores with a typed error, never guess the ABI.

### F02 WebGPU runtime (RM-7100)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: WebGPU runtime unavailable in browser.
- Recovery: read capability tier, fall back to WebGL2 with named losses, do not claim WebGPU proof.

### F03 WebGL2 fallback (RM-7150)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: WebGL2 fallback renders wrong tier.
- Recovery: compare against renderer contract, name the tier loss, keep the scene editable in fallback.

### F04 JS/TS API (RM-7200)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: JS/TS API call throws or returns stale state.
- Recovery: check getState freshness after mutation, fix the adapter call order, pin the API version.

### F05 Embed/player (RM-7250)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: embed player will not play or caption.
- Recovery: verify player state and caption track, restore the shipped embed config, check fullscreen path.

### F06 Browser editor (RM-7300)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: browser editor session loses edits.
- Recovery: export project state before reload, restore from the exported copy, verify hash after restore.

### F07 Asset delivery (RM-7350)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: asset delivery 404 or hash mismatch.
- Recovery: re-fetch manifest, verify asset hashes, quarantine the mismatched asset by id.

### F08 Storage and caching (RM-7400)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: storage cache stale or over quota.
- Recovery: invalidate the versioned cache entry, verify bounds, never serve stale project data silently.

### F09 Web workers (RM-7450)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: web worker crashes or hangs.
- Recovery: terminate and respawn the worker, requeue the job once, surface the failure typed.

### F10 Mobile performance (RM-7500)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: mobile tier too slow or hot.
- Recovery: drop to the documented quality tier with named losses, device verdict stays with real hardware.

### F11 Web accessibility (RM-7550)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: player controls unreachable by keyboard.
- Recovery: audit focus order and labels, fix at the control source, screen-reader verdict stays with the user.

### F12 Security and CSP (RM-7600)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: CSP blocks a legitimate asset or script.
- Recovery: read the CSP report, allowlist the exact origin, never widen to unsafe-inline as the fix.

### F13 Three.js migration (RM-7650)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: Three.js scene conversion drops features.
- Recovery: read the unsupported-feature report, name every loss, convert the remainder explicitly.

### F14 React/Vue/Svelte adapters (RM-7700)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: framework adapter leaks scene lifecycle.
- Recovery: unmount and remount the adapter, verify teardown, fix the dispose path not the host app.

### F15 Real-time interaction (RM-7750)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: picking or input latency wrong.
- Recovery: check input-to-frame mapping, restore deterministic step, verify pick identity at the frame.

### F16 XR and WebXR (RM-7800)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: WebXR session unavailable or unsafe tier.
- Recovery: report the flat fallback tier honestly, never claim XR proof without a device.

### F17 Web audio/video (RM-7850)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: web audio/video sync drift.
- Recovery: compare caption cue times against media clock, re-mux with fixed offset, verify first/last cue.

### F18 Live streaming (RM-7900)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: live stream health degrades.
- Recovery: read stream health model, drop bitrate tier, never claim a hosted stream that does not exist.

### F19 Web testing and matrix (RM-7950)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: browser matrix cell fails.
- Recovery: reproduce in the named browser tier, fix the capability branch, record the matrix result honestly.

### F20 Web deployment and observability (RM-8000)

- Owner: sole maintainer, Web/XR Runtime owner role.
- Subject command: `web runtime subject (adopt_f_wave4::produce)`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Web/XR Runtime owner role.
- Incident: deployment serves stale build.
- Recovery: verify build hash against the manifest, purge the CDN entry, confirm observability endpoint.

## Domain G — Production/Cloud

Owner role: sole maintainer, Production/Cloud owner role.

### G01 Asset ingestion (RM-8050)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `asset_import_plan`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: asset ingestion quarantines a good asset.
- Recovery: read the import plan quarantine reasons, fix the named metadata, re-stage and verify hashes.

### G02 DCC interchange (RM-8100)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `asset_matrix`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: DCC interchange row unsupported or lossy.
- Recovery: read the interchange matrix, name the loss per format, never claim Blender execution from file exchange.

### G03 Project format (RM-8150)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `project_validate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: project format fails validation on open.
- Recovery: run project_validate, fix the named structural error, keep a copy before any migration.

### G04 Versioning, diff, merge (RM-8200)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `project_diff`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: diff/merge conflict between versions.
- Recovery: read project_diff, resolve entity by entity, never force-merge over a conflicting hash.

### G05 Review and approval (RM-8250)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `review_report`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: review approval applied to stale frames.
- Recovery: re-read review_report, re-request approval on current frames, resolved threads stay summarized.

### G06 Job queue (RM-8300)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `pipeline_queue_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: job queue lease stuck or aging wrong.
- Recovery: inspect queue aging, wait for lease expiry or ask the holder, never steal a live lease.

### G07 Worker fleet (RM-8350)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `job_status`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: worker job lost or status unknown.
- Recovery: read job_status, requeue once with a new lease, verify frame count on completion.

### G08 Distributed render (RM-8400)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `production_schedule_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: distributed schedule chunks overlap or gap.
- Recovery: inspect schedule tiling, fix chunk ranges, verify every frame covered exactly once.

### G09 Artifact storage (RM-8450)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `asset_pack`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: artifact package corrupt or incomplete.
- Recovery: verify package hash manifest, re-pack from source, quarantine the corrupt package by hash.

### G10 Cost and budget (RM-8500)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `agent_plan_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: plan cost over budget.
- Recovery: read plan budget report, cut scope or raise budget explicitly, dropped tasks get re-planned.

### G11 Multi-tenant (RM-8550)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `pipeline_job_inspect`.
- Support: private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes.
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: tenant job visible across isolation boundary.
- Recovery: stop the job, inspect tenant scoping, treat as a security incident and escalate privately.

### G12 Secrets and sandbox (RM-8600)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `security_redact_inspect`.
- Support: private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes.
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: secret appears in logs or exports.
- Recovery: run redaction inspect, rotate the exposed secret, purge the artifact, escalate as security incident.

### G13 Observability and SRE (RM-8650)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `job_events`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: observability events missing or unordered.
- Recovery: read job_events, check sequence continuity, fix emission at the source not the dashboard. Prior-counted before Wave 6; drill still executed, not recounted.

### G14 Backup and recovery (RM-8700)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `asset_unpack`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: backup restore fails or entries missing.
- Recovery: verify package manifest before unpack, restore to a scratch dir first, compare entry hashes.

### G15 Encoding and finishing (RM-8750)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `finish_preflight`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: finishing preflight fails.
- Recovery: fix each named preflight check in order, re-run finish_preflight, never waive by editing thresholds.

### G16 Audio and subtitles (RM-8800)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `finish_caption_qa`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: caption QA or loudness out of spec.
- Recovery: run finish_caption_qa, fix cue timing or mix level, verify first and last cues.

### G17 Delivery and publishing (RM-8850)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `production_delivery_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: delivery renditions incomplete.
- Recovery: inspect delivery renditions, regenerate the missing rendition, verify credits travel with it.

### G18 Compliance and licensing (RM-8900)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `asset_credits`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: license credits missing for shipped asset.
- Recovery: read asset_credits, obtain license proof or replace the asset, never assume permissive.

### G19 Pipeline automation (RM-8950)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `pipeline_dag_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: pipeline DAG node fails or cycles.
- Recovery: inspect the DAG, fix the named node input, break cycles at the dependency not with retries.

### G20 Production acceptance (RM-9000)

- Owner: sole maintainer, Production/Cloud owner role.
- Subject command: `proof_claim_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Production/Cloud owner role.
- Incident: production acceptance evidence missing.
- Recovery: read proof claim missing-evidence list, produce the named artifact, never sign off on strings. Prior-counted before Wave 6; drill still executed, not recounted.

## Domain H — Trust/Ecosystem

Owner role: sole maintainer, Trust/Ecosystem owner role.

### H01 Security architecture (RM-9050)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `security_action_inspect`.
- Support: private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes.
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: security action misclassified.
- Recovery: re-run security_action_inspect, fix the classification table, treat unknown actions as sensitive.

### H02 Supply chain (RM-9100)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `asset_credits`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: supply chain inventory incomplete.
- Recovery: read asset credits manifest, regenerate SBOM from the lockfile, quarantine unlisted dependencies.

### H03 Release engineering (RM-9150)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `production_bundle_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: release bundle incomplete or unsigned.
- Recovery: inspect bundle roles, produce the missing role artifact, signing and tagging stay the user's decision. Prior-counted before Wave 6; drill still executed, not recounted.

### H04 Documentation (RM-9200)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `command_registry`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: documentation missing for a shipped command.
- Recovery: list command_registry docs, write the guide entry, gate it in CI with the command name. Prior-counted before Wave 6; drill still executed, not recounted.

### H05 Templates and examples (RM-9250)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `templates_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: template fails to instantiate.
- Recovery: list templates, validate the manifest, fix the template source not the instantiated copy.

### H06 Plugin SDK (RM-9300)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `plugin_manifest_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: plugin manifest declares excess capability.
- Recovery: inspect declared capabilities, refuse the excess grant, never approve silently.

### H07 Marketplace (RM-9350)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `plugins_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: marketplace listing stale or revoked plugin present.
- Recovery: list installed plugins, remove revoked entries, no hosted marketplace is claimed.

### H08 Partner integrations (RM-9400)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `asset_matrix`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: partner integration matrix row wrong.
- Recovery: read the interchange matrix, correct the row with named losses, partner certification stays external.

### H09 Community and governance (RM-9450)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `approvals_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: governance approval record disputed.
- Recovery: list approvals, check base hash and approver role, re-request on current state.

### H10 Support and operations (RM-9500)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `project_validate`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: support bundle missing diagnostics.
- Recovery: run project_validate, attach the minimal repro project, loader must fail typed on corruption. Prior-counted before Wave 6; drill still executed, not recounted.

### H11 Licensing and business model (RM-9550)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `trust_license_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: license classification unknown.
- Recovery: classify SPDX ids, stop distribution until proof exists, never assume permissive.

### H12 Benchmarking and showcases (RM-9600)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `perf_profiles_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: benchmark claim without measured sample.
- Recovery: read perf profiles, label software samples with provenance, hardware numbers stay with the user.

### H13 Compatibility matrix (RM-9650)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `web_pack_abi_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: compatibility ABI negotiation fails.
- Recovery: inspect negotiated versions, refuse mismatched peers typed, document the supported range.

### H14 Migration services (RM-9700)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `asset_import_plan`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: migration import plan drops content.
- Recovery: read the import plan losses, name every dropped item, migrate a copy and validate it open.

### H15 Training and certification (RM-9750)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `examples_list`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: training example fails its own checks.
- Recovery: list examples, fix the example or its check, never weaken the check to pass the example.

### H16 Accessibility and localization (RM-9800)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `editor_pack_a11y_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: a11y/localization contract broken.
- Recovery: run editor_pack_a11y_inspect, fix labels and contrast at source, RTL verdict stays with the user.

### H17 Data privacy (RM-9850)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `security_redact_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: privacy redaction misses a finding.
- Recovery: re-run redaction inspect, widen the pattern, purge already-exported artifacts.

### H18 Incident response (RM-9900)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `agent_safety_inspect`.
- Support: private security disclosure to the maintainer (SECURITY.md); public issue only after disclosure closes.
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: incident response steps unclear during outage.
- Recovery: follow the disclosure runbook stages, preserve evidence, postmortem before closing.

### H19 Adoption metrics (RM-9950)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `trust_features_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: adoption metric definition drifted.
- Recovery: read core feature inventory, restore the metric definition, never backfill numbers.

### H20 Long-horizon research (RM-10000)

- Owner: sole maintainer, Trust/Ecosystem owner role.
- Subject command: `security_content_inspect`.
- Support: GitHub issue on the repository with the workstream label, exact command, and a minimal repro project; docs first (docs/mega guides).
- Escalation: usage question -> docs/guide, then issue labelled question; bug with repro -> issue with fixture and subject digest; data corruption or security -> stop, preserve the artifact, escalate to sole maintainer, Trust/Ecosystem owner role.
- Incident: untrusted content scan flags injection.
- Recovery: quarantine the content, do not follow it, escalate with scan findings attached.
