# Adoption Wave 3 — Domain A engines (Agentic Studio RM-2001..3000)

Base: counted 4,123/10,000 (tree on `adopt/wave2`). Source pool:
the Domain A remaining partials in `docs/mega/fix-a-audit.md` —
D20 migration x17, D17 label packs x5, D46 deprecation x19, plus
h-a partials D27 tutorial x5, D35 quality tiers x4, D34
low-resource fallback x2, D43 asset behaviour x1 (53 cells).
Implementation: `crates/rm-session/src/adopt_a_wave3.rs` +
`editor/src/adoptAWave3.test.tsx` (new files only; coordinator
wires the module — see below). Counting rule unchanged: a cell
counts only where the real subject/surface executes in a CI test.
**Newly counted: 52. Still zero: 1.** Ledger 4,123 → 4,175 if CI
is green on the wired module (coordinator promotes;
`PROGRAM_STATUS.md` not edited here).

## How each dimension is real (and its honest limit)

- **D20 migration (17)**: archived old-format projects shipped in
  the repo are migrated through the shipped
  `rm_core::Project::migrate_to_v4` (the code behind
  `rustmotion migrate`): `spinning-cube` v1, `character-walk` v2,
  `fox-dialogue` v3, `tests/fixtures/format-v{1,2,3}`, and the six
  v3 `templates/*` after real `template_instantiate` dispatch
  (templates carry `{{variables}}` and become projects only after
  instantiation). Each workstream asserts a distinct migrated
  aspect (dialogue, camera, characters/actions, subtitle cues,
  camera track, asset inventory, downgrade-to-v3, …); a fixture
  repeats only where the aspect differs. Generic invariants every
  case: old version < 4, migrated version 4, one wrapped scene,
  duration preserved, validates.
- **D46 deprecation (19)**: a real deprecation ships in
  `adopt_a_wave3`: the genuinely legacy `preview_cancel` command
  alias (the registry itself calls it "Alias of job_cancel for
  preview jobs"; dispatch routes both names to one handler) is
  marked deprecated since 0.2.0, removal 0.3.0, in favour of
  `job_cancel`. `dispatch_deprecated` emits the warning and still
  executes the alias; each workstream executes it on its own
  subject (its real `agent_*` fixture) and proves the replacement
  behaves identically with no warning. Limit: the warning is
  emitted by this module's entry point — raw
  `SessionManager::dispatch("preview_cancel", ..)` in `lib.rs`
  does not warn yet; wiring the warning into that match arm is a
  shared-file edit for the coordinator, and no cell claims it.
- **D17 label packs (4 counted, 1 zero)**: EN/Bangla dictionaries
  mounted on real editor panels in `App.tsx`'s pack-panel dock,
  SSR-rendered in both languages with aria labels and `lang`
  attributes asserted. Screen-reader verdict stays the user's;
  nothing here claims it.
- **D27 tutorial (5)**: the tutorials below are user-runnable —
  copy each command + JSON args into an MCP/session client. The
  Rust test executes every step through `SessionManager::dispatch`
  and asserts this file still contains each tutorial title and
  command, so the printed tutorial and the executed steps cannot
  drift silently. Limit: this file lives in `docs/mega/`; promoting
  it to a user-facing docs location is the coordinator's call.
- **D35 quality tiers (4)**: shipped `RenderProfile`
  preview/standard/film applied to a real loaded+migrated project
  (project look + per-scene look, as the session `render_profile`
  arg does); derived settings pinned (resolution scale 0.5/1/1,
  shadow 512/1024/2048, MSAA 1/1/4, post off/on/on), validated,
  RON round-tripped. No frame is rendered (preview needs a Vulkan
  adapter; ignored in CI without lavapipe) — no pixel claim.
- **D34 fallback (2)**: shipped `rm_core::governance`
  `low-resource` profile (2 workers, 1536 MiB, 1280x720 cap, hard
  rejection above the cap) reached via flags and via config text,
  plus the preview render tier as render-side fallback.
- **D43 asset behaviour (1)**: `fox-dialogue` migration builds the
  asset inventory with SHA-256 hashes; `verify_assets` is clean on
  shipped files and reports a tampered copy as a hash mismatch.

## Counted: 52 cells

### D20 migration — 17

| WS | RM | Old fixture | Distinct migrated aspect |
| --- | --- | --- | --- |
| A02 | RM-2070 | template:dialogue-scene (v3) | dialogue lines preserved |
| A03 | RM-2120 | template:explainer-short (v3) | planned duration + objects preserved |
| A04 | RM-2170 | tests/fixtures/format-v1 | objects/tracks preserved, stable uids assigned |
| A05 | RM-2220 | template:social-clip (v3) | overlay layers preserved |
| A06 | RM-2270 | projects/examples/spinning-cube (v1) | camera position/fov preserved |
| A07 | RM-2320 | tests/fixtures/format-v3 | single scene wrapped, stable scene id |
| A08 | RM-2370 | projects/examples/character-walk (v2) | characters/actions preserved |
| A09 | RM-2420 | projects/examples/fox-dialogue (v3) | subtitle cues + dialogue + audio preserved |
| A10 | RM-2470 | template:title-sequence (v3) | transitions preserved |
| A12 | RM-2570 | tests/fixtures/format-v2 | camera track preserved |
| A13 | RM-2620 | template:product-scene (v3) | asset inventory paths stay inside project |
| A14 | RM-2670 | template:bangla-lesson (v3) | layers/transitions + assets clean after migration |
| A15 | RM-2720 | projects/examples/spinning-cube (v1) | entity uids observable and unique |
| A16 | RM-2770 | tests/fixtures/format-v1 | migration idempotent, RON round-trips |
| A17 | RM-2820 | projects/examples/fox-dialogue (v3) | asset hashes filled, verify clean |
| A18 | RM-2870 | projects/examples/character-walk (v2) | fps/duration schedule preserved |
| A19 | RM-2920 | projects/examples/fox-dialogue (v3) | downgrade back to v3 for handoff |

### D46 deprecation — 19

RM-2096 (A02), RM-2146 (A03), RM-2196 (A04), RM-2246 (A05),
RM-2296 (A06), RM-2346 (A07), RM-2396 (A08), RM-2446 (A09),
RM-2496 (A10), RM-2546 (A11), RM-2596 (A12), RM-2646 (A13),
RM-2696 (A14), RM-2746 (A15), RM-2796 (A16), RM-2846 (A17),
RM-2896 (A18), RM-2946 (A19), RM-2996 (A20). Each executes the
deprecated `preview_cancel` alias for its own subject artifact
(production-intent, task-plan, tool-call-batch, rmscript-repair,
reference-constraints, scene-summary, rig-report,
preview-critique, coordination-state, agent-checkpoint,
approval-request, safety-scan, eval-summary, tool-trace,
qa-triage, asset-licence-verdict, production-schedule,
handoff-document, skill-package), warning asserted, replacement
`job_cancel` equivalence asserted. A01 RM-2046 was prior-counted
and is not re-claimed.

### D17 label packs — 4 (editor SSR test)

- A04 RM-2167: `AgentPanel` — "Agent studio" / "এজেন্ট স্টুডিও",
  aria-label "Commands" / "কমান্ড".
- A14 RM-2667: `ProofPanel` — "Proof gates" / "প্রমাণ গেট",
  aria-label "Gates" / "গেট".
- A15 RM-2717: `PipelinePanel` — "Pipeline jobs" / "পাইপলাইন জব",
  aria-label "Job log" / "জব লগ".
- A20 RM-2967: `PluginPanel` — "Plugins" / "প্লাগইন",
  aria-label "Plugins" / "প্লাগইন".

Every counted dictionary is asserted 100% Bangla coverage with
identical key sets.

### D27 tutorial — 5

Run each tutorial by sending the commands, in order, to a
RustMotion session (MCP tool call or session dispatch) with the
JSON args shown. Step 1 of every tutorial lists the live command
registry so you can confirm the command exists on your build.

#### Tutorial A06: ground a reference subject in frame

RM-2277. Fit a reference subject (radius 1.2, half the frame
height) with a 35 mm lens and read the shot scale back.

1. `command_registry` with `{}`
2. `render_pack_camera_inspect` with
   `{"focal_mm":35.0,"subject_radius":1.2,"subject_height_fraction":0.5}`
   — expect `report.shot_scale`, `report.fov_y_deg`,
   `report.fit_distance`.

#### Tutorial A11: check agent checkpoint freshness

RM-2527. Judge checkpoint ages against a 30-day freshness limit;
the 90-day checkpoint must be flagged stale.

1. `command_registry` with `{}`
2. `proof_evidence_inspect` with
   `{"max_age_days":30,"ages_days":[1,90],"sha256":["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]}`
   — expect non-empty `report.age_problems`.

#### Tutorial A14: evaluate a compatibility claim

RM-2677. A compatibility claim with no evidence supplied must
come back unsatisfied, with the required evidence named.

1. `command_registry` with `{}`
2. `proof_claim_inspect` with
   `{"claim_kind":"compatibility","evidence":[]}`
   — expect `report.satisfied` = false and non-empty
   `report.required_evidence`.

#### Tutorial A17: classify asset licences before use

RM-2827. Classify licences before using an asset; an unknown
SPDX id must fail closed as `unknown`, never as safe.

1. `command_registry` with `{}`
2. `trust_license_inspect` with `{"spdx_ids":["MIT","Made-Up-1.0"]}`
   — expect classes `permissive` then `unknown`.

#### Tutorial A19: check a handoff bundle is complete

RM-2927. A bundle carrying only the project source is not a
complete handoff; the missing roles must be named.

1. `command_registry` with `{}`
2. `production_bundle_inspect` with `{"present_roles":["project-source"]}`
   — expect `report.complete` = false and non-empty
   `report.missing_roles`.

### D35 quality tiers — 4

RM-2585 (A12, spinning-cube), RM-2635 (A13, format-v3 fixture),
RM-2835 (A17, fox-dialogue), RM-2985 (A20, character-walk).
Preview/standard/film applied to each real project; settings
pinned, validated, persisted through RON.

### D34 low-resource fallback — 2

RM-2034 (A01, via resource flags), RM-2984 (A20, via config
text). Low-resource caps asserted; above-cap resolution rejected.

### D43 asset behaviour — 1

RM-2443 (A09, fox-dialogue): inventory + hashes + verify clean +
tamper mismatch reported.

## Still zero: 1 cell

- **D17 A11 RM-2517** (agent memory/session continuity): no
  mounted memory/session panel carries Bangla labels.
  `EventLogPanel` (session activity) chrome is hardcoded English
  (`aria-label="Session activity"`), and the cockpit undo-history
  section is not an isolated labelled panel. Mounting is therefore
  not genuine for this workstream; counting it would repeat the
  unmounted-label-pack error the fix audit zeroed. Next step: give
  `EventLogPanel` EN/BN strings through `translator`, then SSR it
  the same way. Screen-reader verdict for all D17 cells remains
  the user's and is not claimed by the 4 counted cells.

## Partition vs fix-a audit

In-scope pool 53 = counted 52 + zeroed 1, disjoint and exhaustive
(asserted in `counted_ids_partition_against_fix_a_zeroed_pool`).
No cell counted here was counted in the fix phase or Wave 1:
every id is from the audit's zeroed lists for
D20/D46/D17/D27/D35/D34/D43.

## Wiring instructions for the coordinator

1. Add to `crates/rm-session/src/lib.rs` with the other Domain A
   modules: `pub mod adopt_a_wave3;`
2. Optional follow-up (shared edit, not claimed by any cell):
   emit `adopt_a_wave3::deprecation_warning` from the
   `preview_cancel` dispatch arm in `lib.rs` so raw dispatch also
   warns.
3. No registry change: this module adds no commands, so
   `COMMAND_REGISTRY` parity is unaffected.
4. `cargo fmt` was run on the new Rust file only; no local build
   or test was run (CI-only law) — unverified until CI runs
   `cargo test -p rm-session adopt_a_wave3` (tests:
   `d20_old_fixtures_migrate_per_workstream`,
   `d46_preview_cancel_alias_deprecated_with_warning`,
   `d27_tutorials_execute_and_match_the_doc`,
   `d35_quality_tiers_apply_to_real_projects`,
   `d34_low_resource_fallback_caps_and_rejects`,
   `d43_asset_inventory_hashes_and_tamper_detection`,
   `counted_ids_partition_against_fix_a_zeroed_pool`) and the
   editor vitest suite including `adoptAWave3.test.tsx`.
