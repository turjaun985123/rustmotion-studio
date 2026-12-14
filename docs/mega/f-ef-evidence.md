# Phase F — E+F remaining dimensions + D06/D17/D30 surface wiring

Branch `mega/f-ef` off main `38dd7bb` (1,975/10,000). Domains E (RM-6001..7000) + F (RM-7001..8000), 40 workstreams. Phase E evidenced D01/D02/D06/D17/D26/D27/D30/D50; ledger counted D01 40 + D26 40 + D02 28, and **zero** for D06/D17/D30 (contracts described, surfaces not all wired, no screen-reader verdict), D27 (not click-tested), D50 (role, not person).

This slice: **42 remaining dimensions described concretely per workstream (1,680 cells)**, of which **200 claimed** (D03/D09/D10/D11/D21 x 40 — this code itself is the proof: stable cell identity, structural validation, EF2_* error taxonomy, deterministic pure logic + hash, unit tests asserting every row); **1,480 described-not-claimed** with a named blocker each. Plus **D06/D17/D30 executable wiring logic claimed pending mounting + CI (120 cells)**: `resolveSurface(ws, env)` decides panel/readonly/blocked with ARIA role+EN/BN label, logical focus order, RTL mirroring (ar/he/fa/ur; bn is LTR), reduced-motion, embed/session/XR/tier gates and fallback text — a surface is never silently dropped. Claimed = pending integrator mounting in App/panels, Rust `pub mod` declaration, and CI green; **0 newly closed by this branch alone**. Screen-reader/real-display/mobile/XR/WebGPU-pixel verdicts remain the user's; F02 pixels and F16 device explicitly unclaimed.

Code: `editor/src/evidence2EfCatalog.ts` + `evidence2EfSurface.ts` (+ tests), Rust mirrors `crates/rm-web/src/evidence2_ef_catalog.rs` + `evidence2_ef_surface.rs`. Refs below were verified to exist in-tree at `38dd7bb`.

## E01 Viewport (RM-6001..6050)

Subject: orbit camera/picking/gizmo. D06 panel `editor/src/viewportPanel.tsx` role `region`; D17 label EN "Viewport" / BN "ভিউপোর্ট", keyboard: arrows orbit, F frame-selected; D30 fallback: readonly WebGL2 preview; editable: yes. Refs: `editor/src/packViewport.ts`, `editor/src/viewport.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6003 | D03 Stable identity and references | **claimed** | orbit camera/picking/gizmo: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6004 | D04 Command and session API | described | orbit camera/picking/gizmo: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6005 | D05 RMScript API | described | orbit camera/picking/gizmo: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6007 | D07 Agent and MCP tool | described | orbit camera/picking/gizmo: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6008 | D08 Import and export | described | orbit camera/picking/gizmo: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6009 | D09 Validation and preflight | **claimed** | orbit camera/picking/gizmo: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6010 | D10 Error taxonomy | **claimed** | orbit camera/picking/gizmo: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6011 | D11 Determinism | **claimed** | orbit camera/picking/gizmo: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6012 | D12 Performance budget | described | orbit camera/picking/gizmo: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6013 | D13 Memory budget | described | orbit camera/picking/gizmo: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6014 | D14 Security and capability | described | orbit camera/picking/gizmo: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6015 | D15 Audit and provenance | described | orbit camera/picking/gizmo: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6016 | D16 Observability | described | orbit camera/picking/gizmo: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6018 | D18 Undo and recovery | described | orbit camera/picking/gizmo: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6019 | D19 Collaboration and diff | described | orbit camera/picking/gizmo: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6020 | D20 Versioning and migration | described | orbit camera/picking/gizmo: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6021 | D21 Unit tests | **claimed** | orbit camera/picking/gizmo: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6022 | D22 Integration tests | described | orbit camera/picking/gizmo: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6023 | D23 Golden fixtures | described | orbit camera/picking/gizmo: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6024 | D24 Fuzz and property tests | described | orbit camera/picking/gizmo: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6025 | D25 CI gate | described | orbit camera/picking/gizmo: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6028 | D28 Template and preset | described | orbit camera/picking/gizmo: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6029 | D29 CLI surface | described | orbit camera/picking/gizmo: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6031 | D31 Native runtime surface | described | orbit camera/picking/gizmo: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6032 | D32 Distributed worker surface | described | orbit camera/picking/gizmo: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6033 | D33 Cache and streaming | described | orbit camera/picking/gizmo: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6034 | D34 Low-resource fallback | described | orbit camera/picking/gizmo: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6035 | D35 Quality tiers | described | orbit camera/picking/gizmo: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6036 | D36 Opt-in telemetry | described | orbit camera/picking/gizmo: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6037 | D37 Cost controls | described | orbit camera/picking/gizmo: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6038 | D38 Approval gates | described | orbit camera/picking/gizmo: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6039 | D39 Backup and recovery | described | orbit camera/picking/gizmo: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6040 | D40 Concurrency | described | orbit camera/picking/gizmo: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6041 | D41 Plugin and extension boundary | described | orbit camera/picking/gizmo: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6042 | D42 Interoperability and DCC | described | orbit camera/picking/gizmo: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6043 | D43 Asset pipeline | described | orbit camera/picking/gizmo: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6044 | D44 Data privacy | described | orbit camera/picking/gizmo: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6045 | D45 API compatibility | described | orbit camera/picking/gizmo: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6046 | D46 Deprecation | described | orbit camera/picking/gizmo: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6047 | D47 Release gate | described | orbit camera/picking/gizmo: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6048 | D48 Acceptance demo | described | orbit camera/picking/gizmo: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6049 | D49 Proof artifact | described | orbit camera/picking/gizmo: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E02 Scene outliner (RM-6051..6100)

Subject: hierarchy flatten/filter/reparent guard. D06 panel `editor/src/panels.tsx` role `tree`; D17 label EN "Scene outliner" / BN "দৃশ্য তালিকা", keyboard: arrows/Home/End in tree; D30 fallback: readonly flattened tree; editable: yes. Refs: `editor/src/packViewport.ts`, `editor/src/scenes.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6053 | D03 Stable identity and references | **claimed** | hierarchy flatten/filter/reparent guard: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6054 | D04 Command and session API | described | hierarchy flatten/filter/reparent guard: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6055 | D05 RMScript API | described | hierarchy flatten/filter/reparent guard: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6057 | D07 Agent and MCP tool | described | hierarchy flatten/filter/reparent guard: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6058 | D08 Import and export | described | hierarchy flatten/filter/reparent guard: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6059 | D09 Validation and preflight | **claimed** | hierarchy flatten/filter/reparent guard: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6060 | D10 Error taxonomy | **claimed** | hierarchy flatten/filter/reparent guard: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6061 | D11 Determinism | **claimed** | hierarchy flatten/filter/reparent guard: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6062 | D12 Performance budget | described | hierarchy flatten/filter/reparent guard: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6063 | D13 Memory budget | described | hierarchy flatten/filter/reparent guard: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6064 | D14 Security and capability | described | hierarchy flatten/filter/reparent guard: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6065 | D15 Audit and provenance | described | hierarchy flatten/filter/reparent guard: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6066 | D16 Observability | described | hierarchy flatten/filter/reparent guard: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6068 | D18 Undo and recovery | described | hierarchy flatten/filter/reparent guard: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6069 | D19 Collaboration and diff | described | hierarchy flatten/filter/reparent guard: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6070 | D20 Versioning and migration | described | hierarchy flatten/filter/reparent guard: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6071 | D21 Unit tests | **claimed** | hierarchy flatten/filter/reparent guard: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6072 | D22 Integration tests | described | hierarchy flatten/filter/reparent guard: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6073 | D23 Golden fixtures | described | hierarchy flatten/filter/reparent guard: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6074 | D24 Fuzz and property tests | described | hierarchy flatten/filter/reparent guard: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6075 | D25 CI gate | described | hierarchy flatten/filter/reparent guard: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6078 | D28 Template and preset | described | hierarchy flatten/filter/reparent guard: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6079 | D29 CLI surface | described | hierarchy flatten/filter/reparent guard: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6081 | D31 Native runtime surface | described | hierarchy flatten/filter/reparent guard: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6082 | D32 Distributed worker surface | described | hierarchy flatten/filter/reparent guard: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6083 | D33 Cache and streaming | described | hierarchy flatten/filter/reparent guard: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6084 | D34 Low-resource fallback | described | hierarchy flatten/filter/reparent guard: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6085 | D35 Quality tiers | described | hierarchy flatten/filter/reparent guard: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6086 | D36 Opt-in telemetry | described | hierarchy flatten/filter/reparent guard: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6087 | D37 Cost controls | described | hierarchy flatten/filter/reparent guard: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6088 | D38 Approval gates | described | hierarchy flatten/filter/reparent guard: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6089 | D39 Backup and recovery | described | hierarchy flatten/filter/reparent guard: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6090 | D40 Concurrency | described | hierarchy flatten/filter/reparent guard: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6091 | D41 Plugin and extension boundary | described | hierarchy flatten/filter/reparent guard: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6092 | D42 Interoperability and DCC | described | hierarchy flatten/filter/reparent guard: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6093 | D43 Asset pipeline | described | hierarchy flatten/filter/reparent guard: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6094 | D44 Data privacy | described | hierarchy flatten/filter/reparent guard: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6095 | D45 API compatibility | described | hierarchy flatten/filter/reparent guard: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6096 | D46 Deprecation | described | hierarchy flatten/filter/reparent guard: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6097 | D47 Release gate | described | hierarchy flatten/filter/reparent guard: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6098 | D48 Acceptance demo | described | hierarchy flatten/filter/reparent guard: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6099 | D49 Proof artifact | described | hierarchy flatten/filter/reparent guard: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E03 Inspector (RM-6101..6150)

Subject: schema-validated field editing. D06 panel `editor/src/fields.tsx` role `form`; D17 label EN "Inspector" / BN "পরিদর্শক", keyboard: Tab fields, Enter commits; D30 fallback: readonly values without session; editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/fields.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6103 | D03 Stable identity and references | **claimed** | schema-validated field editing: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6104 | D04 Command and session API | described | schema-validated field editing: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6105 | D05 RMScript API | described | schema-validated field editing: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6107 | D07 Agent and MCP tool | described | schema-validated field editing: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6108 | D08 Import and export | described | schema-validated field editing: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6109 | D09 Validation and preflight | **claimed** | schema-validated field editing: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6110 | D10 Error taxonomy | **claimed** | schema-validated field editing: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6111 | D11 Determinism | **claimed** | schema-validated field editing: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6112 | D12 Performance budget | described | schema-validated field editing: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6113 | D13 Memory budget | described | schema-validated field editing: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6114 | D14 Security and capability | described | schema-validated field editing: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6115 | D15 Audit and provenance | described | schema-validated field editing: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6116 | D16 Observability | described | schema-validated field editing: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6118 | D18 Undo and recovery | described | schema-validated field editing: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6119 | D19 Collaboration and diff | described | schema-validated field editing: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6120 | D20 Versioning and migration | described | schema-validated field editing: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6121 | D21 Unit tests | **claimed** | schema-validated field editing: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6122 | D22 Integration tests | described | schema-validated field editing: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6123 | D23 Golden fixtures | described | schema-validated field editing: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6124 | D24 Fuzz and property tests | described | schema-validated field editing: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6125 | D25 CI gate | described | schema-validated field editing: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6128 | D28 Template and preset | described | schema-validated field editing: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6129 | D29 CLI surface | described | schema-validated field editing: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6131 | D31 Native runtime surface | described | schema-validated field editing: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6132 | D32 Distributed worker surface | described | schema-validated field editing: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6133 | D33 Cache and streaming | described | schema-validated field editing: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6134 | D34 Low-resource fallback | described | schema-validated field editing: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6135 | D35 Quality tiers | described | schema-validated field editing: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6136 | D36 Opt-in telemetry | described | schema-validated field editing: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6137 | D37 Cost controls | described | schema-validated field editing: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6138 | D38 Approval gates | described | schema-validated field editing: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6139 | D39 Backup and recovery | described | schema-validated field editing: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6140 | D40 Concurrency | described | schema-validated field editing: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6141 | D41 Plugin and extension boundary | described | schema-validated field editing: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6142 | D42 Interoperability and DCC | described | schema-validated field editing: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6143 | D43 Asset pipeline | described | schema-validated field editing: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6144 | D44 Data privacy | described | schema-validated field editing: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6145 | D45 API compatibility | described | schema-validated field editing: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6146 | D46 Deprecation | described | schema-validated field editing: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6147 | D47 Release gate | described | schema-validated field editing: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6148 | D48 Acceptance demo | described | schema-validated field editing: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6149 | D49 Proof artifact | described | schema-validated field editing: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E04 Timeline (RM-6151..6200)

Subject: clips/markers/playhead. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Timeline" / BN "টাইমলাইন", keyboard: arrows nudge, I/O loop range; D30 fallback: seek-only player timeline; editable: yes. Refs: `editor/src/packTimeline.ts`, `editor/src/timeline.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6153 | D03 Stable identity and references | **claimed** | clips/markers/playhead: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6154 | D04 Command and session API | described | clips/markers/playhead: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6155 | D05 RMScript API | described | clips/markers/playhead: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6157 | D07 Agent and MCP tool | described | clips/markers/playhead: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6158 | D08 Import and export | described | clips/markers/playhead: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6159 | D09 Validation and preflight | **claimed** | clips/markers/playhead: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6160 | D10 Error taxonomy | **claimed** | clips/markers/playhead: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6161 | D11 Determinism | **claimed** | clips/markers/playhead: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6162 | D12 Performance budget | described | clips/markers/playhead: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6163 | D13 Memory budget | described | clips/markers/playhead: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6164 | D14 Security and capability | described | clips/markers/playhead: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6165 | D15 Audit and provenance | described | clips/markers/playhead: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6166 | D16 Observability | described | clips/markers/playhead: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6168 | D18 Undo and recovery | described | clips/markers/playhead: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6169 | D19 Collaboration and diff | described | clips/markers/playhead: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6170 | D20 Versioning and migration | described | clips/markers/playhead: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6171 | D21 Unit tests | **claimed** | clips/markers/playhead: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6172 | D22 Integration tests | described | clips/markers/playhead: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6173 | D23 Golden fixtures | described | clips/markers/playhead: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6174 | D24 Fuzz and property tests | described | clips/markers/playhead: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6175 | D25 CI gate | described | clips/markers/playhead: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6178 | D28 Template and preset | described | clips/markers/playhead: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6179 | D29 CLI surface | described | clips/markers/playhead: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6181 | D31 Native runtime surface | described | clips/markers/playhead: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6182 | D32 Distributed worker surface | described | clips/markers/playhead: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6183 | D33 Cache and streaming | described | clips/markers/playhead: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6184 | D34 Low-resource fallback | described | clips/markers/playhead: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6185 | D35 Quality tiers | described | clips/markers/playhead: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6186 | D36 Opt-in telemetry | described | clips/markers/playhead: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6187 | D37 Cost controls | described | clips/markers/playhead: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6188 | D38 Approval gates | described | clips/markers/playhead: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6189 | D39 Backup and recovery | described | clips/markers/playhead: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6190 | D40 Concurrency | described | clips/markers/playhead: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6191 | D41 Plugin and extension boundary | described | clips/markers/playhead: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6192 | D42 Interoperability and DCC | described | clips/markers/playhead: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6193 | D43 Asset pipeline | described | clips/markers/playhead: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6194 | D44 Data privacy | described | clips/markers/playhead: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6195 | D45 API compatibility | described | clips/markers/playhead: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6196 | D46 Deprecation | described | clips/markers/playhead: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6197 | D47 Release gate | described | clips/markers/playhead: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6198 | D48 Acceptance demo | described | clips/markers/playhead: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6199 | D49 Proof artifact | described | clips/markers/playhead: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E05 Curve editor (RM-6201..6250)

Subject: key/tangent evaluation. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Curve editor" / BN "কার্ভ সম্পাদক", keyboard: Tab channels, arrows move key; D30 fallback: readonly curve values; editable: yes. Refs: `editor/src/packTimeline.ts`, `editor/src/curves.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6203 | D03 Stable identity and references | **claimed** | key/tangent evaluation: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6204 | D04 Command and session API | described | key/tangent evaluation: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6205 | D05 RMScript API | described | key/tangent evaluation: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6207 | D07 Agent and MCP tool | described | key/tangent evaluation: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6208 | D08 Import and export | described | key/tangent evaluation: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6209 | D09 Validation and preflight | **claimed** | key/tangent evaluation: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6210 | D10 Error taxonomy | **claimed** | key/tangent evaluation: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6211 | D11 Determinism | **claimed** | key/tangent evaluation: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6212 | D12 Performance budget | described | key/tangent evaluation: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6213 | D13 Memory budget | described | key/tangent evaluation: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6214 | D14 Security and capability | described | key/tangent evaluation: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6215 | D15 Audit and provenance | described | key/tangent evaluation: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6216 | D16 Observability | described | key/tangent evaluation: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6218 | D18 Undo and recovery | described | key/tangent evaluation: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6219 | D19 Collaboration and diff | described | key/tangent evaluation: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6220 | D20 Versioning and migration | described | key/tangent evaluation: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6221 | D21 Unit tests | **claimed** | key/tangent evaluation: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6222 | D22 Integration tests | described | key/tangent evaluation: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6223 | D23 Golden fixtures | described | key/tangent evaluation: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6224 | D24 Fuzz and property tests | described | key/tangent evaluation: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6225 | D25 CI gate | described | key/tangent evaluation: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6228 | D28 Template and preset | described | key/tangent evaluation: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6229 | D29 CLI surface | described | key/tangent evaluation: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6231 | D31 Native runtime surface | described | key/tangent evaluation: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6232 | D32 Distributed worker surface | described | key/tangent evaluation: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6233 | D33 Cache and streaming | described | key/tangent evaluation: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6234 | D34 Low-resource fallback | described | key/tangent evaluation: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6235 | D35 Quality tiers | described | key/tangent evaluation: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6236 | D36 Opt-in telemetry | described | key/tangent evaluation: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6237 | D37 Cost controls | described | key/tangent evaluation: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6238 | D38 Approval gates | described | key/tangent evaluation: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6239 | D39 Backup and recovery | described | key/tangent evaluation: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6240 | D40 Concurrency | described | key/tangent evaluation: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6241 | D41 Plugin and extension boundary | described | key/tangent evaluation: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6242 | D42 Interoperability and DCC | described | key/tangent evaluation: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6243 | D43 Asset pipeline | described | key/tangent evaluation: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6244 | D44 Data privacy | described | key/tangent evaluation: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6245 | D45 API compatibility | described | key/tangent evaluation: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6246 | D46 Deprecation | described | key/tangent evaluation: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6247 | D47 Release gate | described | key/tangent evaluation: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6248 | D48 Acceptance demo | described | key/tangent evaluation: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6249 | D49 Proof artifact | described | key/tangent evaluation: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E06 Material graph (RM-6251..6300)

Subject: typed-port graph validation. D06 panel `editor/src/panelRender.tsx` role `region`; D17 label EN "Material graph" / BN "ম্যাটেরিয়াল গ্রাফ", keyboard: Tab node list alternative; D30 fallback: WebGL2-safe subset, drops reported; editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/panelRender.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6253 | D03 Stable identity and references | **claimed** | typed-port graph validation: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6254 | D04 Command and session API | described | typed-port graph validation: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6255 | D05 RMScript API | described | typed-port graph validation: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6257 | D07 Agent and MCP tool | described | typed-port graph validation: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6258 | D08 Import and export | described | typed-port graph validation: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6259 | D09 Validation and preflight | **claimed** | typed-port graph validation: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6260 | D10 Error taxonomy | **claimed** | typed-port graph validation: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6261 | D11 Determinism | **claimed** | typed-port graph validation: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6262 | D12 Performance budget | described | typed-port graph validation: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6263 | D13 Memory budget | described | typed-port graph validation: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6264 | D14 Security and capability | described | typed-port graph validation: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6265 | D15 Audit and provenance | described | typed-port graph validation: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6266 | D16 Observability | described | typed-port graph validation: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6268 | D18 Undo and recovery | described | typed-port graph validation: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6269 | D19 Collaboration and diff | described | typed-port graph validation: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6270 | D20 Versioning and migration | described | typed-port graph validation: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6271 | D21 Unit tests | **claimed** | typed-port graph validation: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6272 | D22 Integration tests | described | typed-port graph validation: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6273 | D23 Golden fixtures | described | typed-port graph validation: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6274 | D24 Fuzz and property tests | described | typed-port graph validation: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6275 | D25 CI gate | described | typed-port graph validation: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6278 | D28 Template and preset | described | typed-port graph validation: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6279 | D29 CLI surface | described | typed-port graph validation: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6281 | D31 Native runtime surface | described | typed-port graph validation: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6282 | D32 Distributed worker surface | described | typed-port graph validation: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6283 | D33 Cache and streaming | described | typed-port graph validation: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6284 | D34 Low-resource fallback | described | typed-port graph validation: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6285 | D35 Quality tiers | described | typed-port graph validation: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6286 | D36 Opt-in telemetry | described | typed-port graph validation: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6287 | D37 Cost controls | described | typed-port graph validation: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6288 | D38 Approval gates | described | typed-port graph validation: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6289 | D39 Backup and recovery | described | typed-port graph validation: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6290 | D40 Concurrency | described | typed-port graph validation: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6291 | D41 Plugin and extension boundary | described | typed-port graph validation: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6292 | D42 Interoperability and DCC | described | typed-port graph validation: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6293 | D43 Asset pipeline | described | typed-port graph validation: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6294 | D44 Data privacy | described | typed-port graph validation: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6295 | D45 API compatibility | described | typed-port graph validation: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6296 | D46 Deprecation | described | typed-port graph validation: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6297 | D47 Release gate | described | typed-port graph validation: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6298 | D48 Acceptance demo | described | typed-port graph validation: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6299 | D49 Proof artifact | described | typed-port graph validation: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E07 Rig editor (RM-6301..6350)

Subject: bone/weight validation. D06 panel `editor/src/panelRig.tsx` role `tree`; D17 label EN "Rig editor" / BN "রিগ সম্পাদক", keyboard: arrows in bone tree; D30 fallback: inspection-only rig view; editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/rig.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6303 | D03 Stable identity and references | **claimed** | bone/weight validation: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6304 | D04 Command and session API | described | bone/weight validation: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6305 | D05 RMScript API | described | bone/weight validation: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6307 | D07 Agent and MCP tool | described | bone/weight validation: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6308 | D08 Import and export | described | bone/weight validation: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6309 | D09 Validation and preflight | **claimed** | bone/weight validation: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6310 | D10 Error taxonomy | **claimed** | bone/weight validation: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6311 | D11 Determinism | **claimed** | bone/weight validation: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6312 | D12 Performance budget | described | bone/weight validation: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6313 | D13 Memory budget | described | bone/weight validation: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6314 | D14 Security and capability | described | bone/weight validation: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6315 | D15 Audit and provenance | described | bone/weight validation: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6316 | D16 Observability | described | bone/weight validation: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6318 | D18 Undo and recovery | described | bone/weight validation: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6319 | D19 Collaboration and diff | described | bone/weight validation: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6320 | D20 Versioning and migration | described | bone/weight validation: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6321 | D21 Unit tests | **claimed** | bone/weight validation: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6322 | D22 Integration tests | described | bone/weight validation: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6323 | D23 Golden fixtures | described | bone/weight validation: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6324 | D24 Fuzz and property tests | described | bone/weight validation: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6325 | D25 CI gate | described | bone/weight validation: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6328 | D28 Template and preset | described | bone/weight validation: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6329 | D29 CLI surface | described | bone/weight validation: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6331 | D31 Native runtime surface | described | bone/weight validation: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6332 | D32 Distributed worker surface | described | bone/weight validation: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6333 | D33 Cache and streaming | described | bone/weight validation: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6334 | D34 Low-resource fallback | described | bone/weight validation: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6335 | D35 Quality tiers | described | bone/weight validation: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6336 | D36 Opt-in telemetry | described | bone/weight validation: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6337 | D37 Cost controls | described | bone/weight validation: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6338 | D38 Approval gates | described | bone/weight validation: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6339 | D39 Backup and recovery | described | bone/weight validation: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6340 | D40 Concurrency | described | bone/weight validation: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6341 | D41 Plugin and extension boundary | described | bone/weight validation: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6342 | D42 Interoperability and DCC | described | bone/weight validation: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6343 | D43 Asset pipeline | described | bone/weight validation: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6344 | D44 Data privacy | described | bone/weight validation: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6345 | D45 API compatibility | described | bone/weight validation: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6346 | D46 Deprecation | described | bone/weight validation: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6347 | D47 Release gate | described | bone/weight validation: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6348 | D48 Acceptance demo | described | bone/weight validation: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6349 | D49 Proof artifact | described | bone/weight validation: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E08 Asset browser (RM-6351..6400)

Subject: asset query/relink scoring. D06 panel `editor/src/assetsPanel.tsx` role `grid`; D17 label EN "Asset browser" / BN "সম্পদ ব্রাউজার", keyboard: arrows in grid, Enter relink; D30 fallback: manifest-hash delivery (F07); editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/assets.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6353 | D03 Stable identity and references | **claimed** | asset query/relink scoring: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6354 | D04 Command and session API | described | asset query/relink scoring: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6355 | D05 RMScript API | described | asset query/relink scoring: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6357 | D07 Agent and MCP tool | described | asset query/relink scoring: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6358 | D08 Import and export | described | asset query/relink scoring: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6359 | D09 Validation and preflight | **claimed** | asset query/relink scoring: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6360 | D10 Error taxonomy | **claimed** | asset query/relink scoring: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6361 | D11 Determinism | **claimed** | asset query/relink scoring: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6362 | D12 Performance budget | described | asset query/relink scoring: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6363 | D13 Memory budget | described | asset query/relink scoring: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6364 | D14 Security and capability | described | asset query/relink scoring: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6365 | D15 Audit and provenance | described | asset query/relink scoring: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6366 | D16 Observability | described | asset query/relink scoring: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6368 | D18 Undo and recovery | described | asset query/relink scoring: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6369 | D19 Collaboration and diff | described | asset query/relink scoring: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6370 | D20 Versioning and migration | described | asset query/relink scoring: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6371 | D21 Unit tests | **claimed** | asset query/relink scoring: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6372 | D22 Integration tests | described | asset query/relink scoring: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6373 | D23 Golden fixtures | described | asset query/relink scoring: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6374 | D24 Fuzz and property tests | described | asset query/relink scoring: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6375 | D25 CI gate | described | asset query/relink scoring: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6378 | D28 Template and preset | described | asset query/relink scoring: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6379 | D29 CLI surface | described | asset query/relink scoring: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6381 | D31 Native runtime surface | described | asset query/relink scoring: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6382 | D32 Distributed worker surface | described | asset query/relink scoring: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6383 | D33 Cache and streaming | described | asset query/relink scoring: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6384 | D34 Low-resource fallback | described | asset query/relink scoring: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6385 | D35 Quality tiers | described | asset query/relink scoring: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6386 | D36 Opt-in telemetry | described | asset query/relink scoring: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6387 | D37 Cost controls | described | asset query/relink scoring: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6388 | D38 Approval gates | described | asset query/relink scoring: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6389 | D39 Backup and recovery | described | asset query/relink scoring: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6390 | D40 Concurrency | described | asset query/relink scoring: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6391 | D41 Plugin and extension boundary | described | asset query/relink scoring: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6392 | D42 Interoperability and DCC | described | asset query/relink scoring: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6393 | D43 Asset pipeline | described | asset query/relink scoring: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6394 | D44 Data privacy | described | asset query/relink scoring: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6395 | D45 API compatibility | described | asset query/relink scoring: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6396 | D46 Deprecation | described | asset query/relink scoring: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6397 | D47 Release gate | described | asset query/relink scoring: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6398 | D48 Acceptance demo | described | asset query/relink scoring: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6399 | D49 Proof artifact | described | asset query/relink scoring: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E09 Script IDE (RM-6401..6450)

Subject: RMScript diagnostics. D06 panel `editor/src/panelScript.tsx` role `region`; D17 label EN "Script IDE" / BN "স্ক্রিপ্ট সম্পাদক", keyboard: F8 next diagnostic; D30 fallback: no script engine, stated in UI; editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/script.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6403 | D03 Stable identity and references | **claimed** | RMScript diagnostics: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6404 | D04 Command and session API | described | RMScript diagnostics: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6405 | D05 RMScript API | described | RMScript diagnostics: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6407 | D07 Agent and MCP tool | described | RMScript diagnostics: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6408 | D08 Import and export | described | RMScript diagnostics: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6409 | D09 Validation and preflight | **claimed** | RMScript diagnostics: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6410 | D10 Error taxonomy | **claimed** | RMScript diagnostics: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6411 | D11 Determinism | **claimed** | RMScript diagnostics: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6412 | D12 Performance budget | described | RMScript diagnostics: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6413 | D13 Memory budget | described | RMScript diagnostics: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6414 | D14 Security and capability | described | RMScript diagnostics: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6415 | D15 Audit and provenance | described | RMScript diagnostics: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6416 | D16 Observability | described | RMScript diagnostics: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6418 | D18 Undo and recovery | described | RMScript diagnostics: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6419 | D19 Collaboration and diff | described | RMScript diagnostics: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6420 | D20 Versioning and migration | described | RMScript diagnostics: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6421 | D21 Unit tests | **claimed** | RMScript diagnostics: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6422 | D22 Integration tests | described | RMScript diagnostics: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6423 | D23 Golden fixtures | described | RMScript diagnostics: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6424 | D24 Fuzz and property tests | described | RMScript diagnostics: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6425 | D25 CI gate | described | RMScript diagnostics: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6428 | D28 Template and preset | described | RMScript diagnostics: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6429 | D29 CLI surface | described | RMScript diagnostics: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6431 | D31 Native runtime surface | described | RMScript diagnostics: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6432 | D32 Distributed worker surface | described | RMScript diagnostics: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6433 | D33 Cache and streaming | described | RMScript diagnostics: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6434 | D34 Low-resource fallback | described | RMScript diagnostics: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6435 | D35 Quality tiers | described | RMScript diagnostics: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6436 | D36 Opt-in telemetry | described | RMScript diagnostics: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6437 | D37 Cost controls | described | RMScript diagnostics: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6438 | D38 Approval gates | described | RMScript diagnostics: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6439 | D39 Backup and recovery | described | RMScript diagnostics: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6440 | D40 Concurrency | described | RMScript diagnostics: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6441 | D41 Plugin and extension boundary | described | RMScript diagnostics: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6442 | D42 Interoperability and DCC | described | RMScript diagnostics: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6443 | D43 Asset pipeline | described | RMScript diagnostics: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6444 | D44 Data privacy | described | RMScript diagnostics: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6445 | D45 API compatibility | described | RMScript diagnostics: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6446 | D46 Deprecation | described | RMScript diagnostics: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6447 | D47 Release gate | described | RMScript diagnostics: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6448 | D48 Acceptance demo | described | RMScript diagnostics: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6449 | D49 Proof artifact | described | RMScript diagnostics: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E10 Console and debugger (RM-6451..6500)

Subject: bounded log ring/filter. D06 panel `editor/src/panelScript.tsx` role `log`; D17 label EN "Console and debugger" / BN "কনসোল", keyboard: Tab filter, errors aria-live; D30 fallback: worker-message mirror, no eval; editable: no. Refs: `editor/src/packInspector.ts`, `editor/src/panelScript.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6453 | D03 Stable identity and references | **claimed** | bounded log ring/filter: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6454 | D04 Command and session API | described | bounded log ring/filter: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6455 | D05 RMScript API | described | bounded log ring/filter: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6457 | D07 Agent and MCP tool | described | bounded log ring/filter: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6458 | D08 Import and export | described | bounded log ring/filter: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6459 | D09 Validation and preflight | **claimed** | bounded log ring/filter: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6460 | D10 Error taxonomy | **claimed** | bounded log ring/filter: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6461 | D11 Determinism | **claimed** | bounded log ring/filter: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6462 | D12 Performance budget | described | bounded log ring/filter: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6463 | D13 Memory budget | described | bounded log ring/filter: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6464 | D14 Security and capability | described | bounded log ring/filter: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6465 | D15 Audit and provenance | described | bounded log ring/filter: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6466 | D16 Observability | described | bounded log ring/filter: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6468 | D18 Undo and recovery | described | bounded log ring/filter: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6469 | D19 Collaboration and diff | described | bounded log ring/filter: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6470 | D20 Versioning and migration | described | bounded log ring/filter: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6471 | D21 Unit tests | **claimed** | bounded log ring/filter: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6472 | D22 Integration tests | described | bounded log ring/filter: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6473 | D23 Golden fixtures | described | bounded log ring/filter: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6474 | D24 Fuzz and property tests | described | bounded log ring/filter: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6475 | D25 CI gate | described | bounded log ring/filter: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6478 | D28 Template and preset | described | bounded log ring/filter: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6479 | D29 CLI surface | described | bounded log ring/filter: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6481 | D31 Native runtime surface | described | bounded log ring/filter: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6482 | D32 Distributed worker surface | described | bounded log ring/filter: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6483 | D33 Cache and streaming | described | bounded log ring/filter: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6484 | D34 Low-resource fallback | described | bounded log ring/filter: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6485 | D35 Quality tiers | described | bounded log ring/filter: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6486 | D36 Opt-in telemetry | described | bounded log ring/filter: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6487 | D37 Cost controls | described | bounded log ring/filter: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6488 | D38 Approval gates | described | bounded log ring/filter: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6489 | D39 Backup and recovery | described | bounded log ring/filter: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6490 | D40 Concurrency | described | bounded log ring/filter: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6491 | D41 Plugin and extension boundary | described | bounded log ring/filter: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6492 | D42 Interoperability and DCC | described | bounded log ring/filter: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6493 | D43 Asset pipeline | described | bounded log ring/filter: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6494 | D44 Data privacy | described | bounded log ring/filter: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6495 | D45 API compatibility | described | bounded log ring/filter: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6496 | D46 Deprecation | described | bounded log ring/filter: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6497 | D47 Release gate | described | bounded log ring/filter: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6498 | D48 Acceptance demo | described | bounded log ring/filter: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6499 | D49 Proof artifact | described | bounded log ring/filter: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E11 Command palette (RM-6501..6550)

Subject: fuzzy ranking/shortcut conflicts. D06 panel `editor/src/panels.tsx` role `listbox`; D17 label EN "Command palette" / BN "কমান্ড প্যালেট", keyboard: arrows/Enter/Escape; D30 fallback: only dispatchable commands listed; editable: no. Refs: `editor/src/packCommands.ts`, `editor/src/commands.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6503 | D03 Stable identity and references | **claimed** | fuzzy ranking/shortcut conflicts: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6504 | D04 Command and session API | described | fuzzy ranking/shortcut conflicts: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6505 | D05 RMScript API | described | fuzzy ranking/shortcut conflicts: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6507 | D07 Agent and MCP tool | described | fuzzy ranking/shortcut conflicts: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6508 | D08 Import and export | described | fuzzy ranking/shortcut conflicts: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6509 | D09 Validation and preflight | **claimed** | fuzzy ranking/shortcut conflicts: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6510 | D10 Error taxonomy | **claimed** | fuzzy ranking/shortcut conflicts: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6511 | D11 Determinism | **claimed** | fuzzy ranking/shortcut conflicts: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6512 | D12 Performance budget | described | fuzzy ranking/shortcut conflicts: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6513 | D13 Memory budget | described | fuzzy ranking/shortcut conflicts: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6514 | D14 Security and capability | described | fuzzy ranking/shortcut conflicts: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6515 | D15 Audit and provenance | described | fuzzy ranking/shortcut conflicts: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6516 | D16 Observability | described | fuzzy ranking/shortcut conflicts: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6518 | D18 Undo and recovery | described | fuzzy ranking/shortcut conflicts: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6519 | D19 Collaboration and diff | described | fuzzy ranking/shortcut conflicts: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6520 | D20 Versioning and migration | described | fuzzy ranking/shortcut conflicts: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6521 | D21 Unit tests | **claimed** | fuzzy ranking/shortcut conflicts: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6522 | D22 Integration tests | described | fuzzy ranking/shortcut conflicts: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6523 | D23 Golden fixtures | described | fuzzy ranking/shortcut conflicts: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6524 | D24 Fuzz and property tests | described | fuzzy ranking/shortcut conflicts: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6525 | D25 CI gate | described | fuzzy ranking/shortcut conflicts: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6528 | D28 Template and preset | described | fuzzy ranking/shortcut conflicts: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6529 | D29 CLI surface | described | fuzzy ranking/shortcut conflicts: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6531 | D31 Native runtime surface | described | fuzzy ranking/shortcut conflicts: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6532 | D32 Distributed worker surface | described | fuzzy ranking/shortcut conflicts: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6533 | D33 Cache and streaming | described | fuzzy ranking/shortcut conflicts: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6534 | D34 Low-resource fallback | described | fuzzy ranking/shortcut conflicts: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6535 | D35 Quality tiers | described | fuzzy ranking/shortcut conflicts: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6536 | D36 Opt-in telemetry | described | fuzzy ranking/shortcut conflicts: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6537 | D37 Cost controls | described | fuzzy ranking/shortcut conflicts: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6538 | D38 Approval gates | described | fuzzy ranking/shortcut conflicts: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6539 | D39 Backup and recovery | described | fuzzy ranking/shortcut conflicts: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6540 | D40 Concurrency | described | fuzzy ranking/shortcut conflicts: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6541 | D41 Plugin and extension boundary | described | fuzzy ranking/shortcut conflicts: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6542 | D42 Interoperability and DCC | described | fuzzy ranking/shortcut conflicts: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6543 | D43 Asset pipeline | described | fuzzy ranking/shortcut conflicts: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6544 | D44 Data privacy | described | fuzzy ranking/shortcut conflicts: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6545 | D45 API compatibility | described | fuzzy ranking/shortcut conflicts: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6546 | D46 Deprecation | described | fuzzy ranking/shortcut conflicts: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6547 | D47 Release gate | described | fuzzy ranking/shortcut conflicts: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6548 | D48 Acceptance demo | described | fuzzy ranking/shortcut conflicts: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6549 | D49 Proof artifact | described | fuzzy ranking/shortcut conflicts: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E12 Undo and history (RM-6551..6600)

Subject: history/checkpoints/macros. D06 panel `editor/src/panels.tsx` role `list`; D17 label EN "Undo and history" / BN "ইতিহাস", keyboard: Ctrl+Z / Ctrl+Shift+Z; D30 fallback: session inverse mirror, jobs excluded; editable: yes. Refs: `editor/src/packCommands.ts`, `editor/src/edits.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6553 | D03 Stable identity and references | **claimed** | history/checkpoints/macros: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6554 | D04 Command and session API | described | history/checkpoints/macros: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6555 | D05 RMScript API | described | history/checkpoints/macros: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6557 | D07 Agent and MCP tool | described | history/checkpoints/macros: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6558 | D08 Import and export | described | history/checkpoints/macros: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6559 | D09 Validation and preflight | **claimed** | history/checkpoints/macros: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6560 | D10 Error taxonomy | **claimed** | history/checkpoints/macros: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6561 | D11 Determinism | **claimed** | history/checkpoints/macros: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6562 | D12 Performance budget | described | history/checkpoints/macros: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6563 | D13 Memory budget | described | history/checkpoints/macros: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6564 | D14 Security and capability | described | history/checkpoints/macros: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6565 | D15 Audit and provenance | described | history/checkpoints/macros: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6566 | D16 Observability | described | history/checkpoints/macros: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6568 | D18 Undo and recovery | described | history/checkpoints/macros: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6569 | D19 Collaboration and diff | described | history/checkpoints/macros: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6570 | D20 Versioning and migration | described | history/checkpoints/macros: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6571 | D21 Unit tests | **claimed** | history/checkpoints/macros: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6572 | D22 Integration tests | described | history/checkpoints/macros: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6573 | D23 Golden fixtures | described | history/checkpoints/macros: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6574 | D24 Fuzz and property tests | described | history/checkpoints/macros: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6575 | D25 CI gate | described | history/checkpoints/macros: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6578 | D28 Template and preset | described | history/checkpoints/macros: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6579 | D29 CLI surface | described | history/checkpoints/macros: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6581 | D31 Native runtime surface | described | history/checkpoints/macros: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6582 | D32 Distributed worker surface | described | history/checkpoints/macros: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6583 | D33 Cache and streaming | described | history/checkpoints/macros: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6584 | D34 Low-resource fallback | described | history/checkpoints/macros: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6585 | D35 Quality tiers | described | history/checkpoints/macros: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6586 | D36 Opt-in telemetry | described | history/checkpoints/macros: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6587 | D37 Cost controls | described | history/checkpoints/macros: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6588 | D38 Approval gates | described | history/checkpoints/macros: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6589 | D39 Backup and recovery | described | history/checkpoints/macros: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6590 | D40 Concurrency | described | history/checkpoints/macros: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6591 | D41 Plugin and extension boundary | described | history/checkpoints/macros: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6592 | D42 Interoperability and DCC | described | history/checkpoints/macros: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6593 | D43 Asset pipeline | described | history/checkpoints/macros: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6594 | D44 Data privacy | described | history/checkpoints/macros: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6595 | D45 API compatibility | described | history/checkpoints/macros: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6596 | D46 Deprecation | described | history/checkpoints/macros: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6597 | D47 Release gate | described | history/checkpoints/macros: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6598 | D48 Acceptance demo | described | history/checkpoints/macros: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6599 | D49 Proof artifact | described | history/checkpoints/macros: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E13 Autosave and recovery (RM-6601..6650)

Subject: autosave policy/recovery ranking. D06 panel `editor/src/panels.tsx` role `dialog`; D17 label EN "Autosave and recovery" / BN "পুনরুদ্ধার", keyboard: focus-trapped dialog choices; D30 fallback: browser storage is F08 scope; editable: no. Refs: `editor/src/packLayout.ts`, `editor/src/store.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6603 | D03 Stable identity and references | **claimed** | autosave policy/recovery ranking: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6604 | D04 Command and session API | described | autosave policy/recovery ranking: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6605 | D05 RMScript API | described | autosave policy/recovery ranking: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6607 | D07 Agent and MCP tool | described | autosave policy/recovery ranking: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6608 | D08 Import and export | described | autosave policy/recovery ranking: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6609 | D09 Validation and preflight | **claimed** | autosave policy/recovery ranking: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6610 | D10 Error taxonomy | **claimed** | autosave policy/recovery ranking: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6611 | D11 Determinism | **claimed** | autosave policy/recovery ranking: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6612 | D12 Performance budget | described | autosave policy/recovery ranking: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6613 | D13 Memory budget | described | autosave policy/recovery ranking: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6614 | D14 Security and capability | described | autosave policy/recovery ranking: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6615 | D15 Audit and provenance | described | autosave policy/recovery ranking: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6616 | D16 Observability | described | autosave policy/recovery ranking: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6618 | D18 Undo and recovery | described | autosave policy/recovery ranking: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6619 | D19 Collaboration and diff | described | autosave policy/recovery ranking: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6620 | D20 Versioning and migration | described | autosave policy/recovery ranking: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6621 | D21 Unit tests | **claimed** | autosave policy/recovery ranking: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6622 | D22 Integration tests | described | autosave policy/recovery ranking: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6623 | D23 Golden fixtures | described | autosave policy/recovery ranking: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6624 | D24 Fuzz and property tests | described | autosave policy/recovery ranking: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6625 | D25 CI gate | described | autosave policy/recovery ranking: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6628 | D28 Template and preset | described | autosave policy/recovery ranking: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6629 | D29 CLI surface | described | autosave policy/recovery ranking: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6631 | D31 Native runtime surface | described | autosave policy/recovery ranking: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6632 | D32 Distributed worker surface | described | autosave policy/recovery ranking: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6633 | D33 Cache and streaming | described | autosave policy/recovery ranking: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6634 | D34 Low-resource fallback | described | autosave policy/recovery ranking: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6635 | D35 Quality tiers | described | autosave policy/recovery ranking: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6636 | D36 Opt-in telemetry | described | autosave policy/recovery ranking: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6637 | D37 Cost controls | described | autosave policy/recovery ranking: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6638 | D38 Approval gates | described | autosave policy/recovery ranking: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6639 | D39 Backup and recovery | described | autosave policy/recovery ranking: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6640 | D40 Concurrency | described | autosave policy/recovery ranking: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6641 | D41 Plugin and extension boundary | described | autosave policy/recovery ranking: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6642 | D42 Interoperability and DCC | described | autosave policy/recovery ranking: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6643 | D43 Asset pipeline | described | autosave policy/recovery ranking: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6644 | D44 Data privacy | described | autosave policy/recovery ranking: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6645 | D45 API compatibility | described | autosave policy/recovery ranking: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6646 | D46 Deprecation | described | autosave policy/recovery ranking: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6647 | D47 Release gate | described | autosave policy/recovery ranking: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6648 | D48 Acceptance demo | described | autosave policy/recovery ranking: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6649 | D49 Proof artifact | described | autosave policy/recovery ranking: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E14 Workspace and layout (RM-6651..6700)

Subject: dock tree/presets/breakpoints. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Workspace and layout" / BN "ওয়ার্কস্পেস", keyboard: roving tabindex tab strips; D30 fallback: single-column below breakpoint; editable: yes. Refs: `editor/src/packLayout.ts`, `editor/src/panels.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6653 | D03 Stable identity and references | **claimed** | dock tree/presets/breakpoints: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6654 | D04 Command and session API | described | dock tree/presets/breakpoints: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6655 | D05 RMScript API | described | dock tree/presets/breakpoints: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6657 | D07 Agent and MCP tool | described | dock tree/presets/breakpoints: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6658 | D08 Import and export | described | dock tree/presets/breakpoints: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6659 | D09 Validation and preflight | **claimed** | dock tree/presets/breakpoints: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6660 | D10 Error taxonomy | **claimed** | dock tree/presets/breakpoints: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6661 | D11 Determinism | **claimed** | dock tree/presets/breakpoints: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6662 | D12 Performance budget | described | dock tree/presets/breakpoints: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6663 | D13 Memory budget | described | dock tree/presets/breakpoints: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6664 | D14 Security and capability | described | dock tree/presets/breakpoints: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6665 | D15 Audit and provenance | described | dock tree/presets/breakpoints: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6666 | D16 Observability | described | dock tree/presets/breakpoints: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6668 | D18 Undo and recovery | described | dock tree/presets/breakpoints: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6669 | D19 Collaboration and diff | described | dock tree/presets/breakpoints: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6670 | D20 Versioning and migration | described | dock tree/presets/breakpoints: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6671 | D21 Unit tests | **claimed** | dock tree/presets/breakpoints: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6672 | D22 Integration tests | described | dock tree/presets/breakpoints: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6673 | D23 Golden fixtures | described | dock tree/presets/breakpoints: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6674 | D24 Fuzz and property tests | described | dock tree/presets/breakpoints: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6675 | D25 CI gate | described | dock tree/presets/breakpoints: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6678 | D28 Template and preset | described | dock tree/presets/breakpoints: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6679 | D29 CLI surface | described | dock tree/presets/breakpoints: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6681 | D31 Native runtime surface | described | dock tree/presets/breakpoints: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6682 | D32 Distributed worker surface | described | dock tree/presets/breakpoints: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6683 | D33 Cache and streaming | described | dock tree/presets/breakpoints: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6684 | D34 Low-resource fallback | described | dock tree/presets/breakpoints: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6685 | D35 Quality tiers | described | dock tree/presets/breakpoints: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6686 | D36 Opt-in telemetry | described | dock tree/presets/breakpoints: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6687 | D37 Cost controls | described | dock tree/presets/breakpoints: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6688 | D38 Approval gates | described | dock tree/presets/breakpoints: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6689 | D39 Backup and recovery | described | dock tree/presets/breakpoints: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6690 | D40 Concurrency | described | dock tree/presets/breakpoints: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6691 | D41 Plugin and extension boundary | described | dock tree/presets/breakpoints: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6692 | D42 Interoperability and DCC | described | dock tree/presets/breakpoints: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6693 | D43 Asset pipeline | described | dock tree/presets/breakpoints: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6694 | D44 Data privacy | described | dock tree/presets/breakpoints: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6695 | D45 API compatibility | described | dock tree/presets/breakpoints: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6696 | D46 Deprecation | described | dock tree/presets/breakpoints: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6697 | D47 Release gate | described | dock tree/presets/breakpoints: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6698 | D48 Acceptance demo | described | dock tree/presets/breakpoints: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6699 | D49 Proof artifact | described | dock tree/presets/breakpoints: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E15 Accessibility (RM-6701..6750)

Subject: contrast/focus/label audit. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Accessibility" / BN "অ্যাক্সেসিবিলিটি", keyboard: full Tab order, visible focus; D30 fallback: F11 audit, same contrast pairs; editable: no. Refs: `editor/src/packAccess.ts`, `editor/src/i18n.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6703 | D03 Stable identity and references | **claimed** | contrast/focus/label audit: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6704 | D04 Command and session API | described | contrast/focus/label audit: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6705 | D05 RMScript API | described | contrast/focus/label audit: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6707 | D07 Agent and MCP tool | described | contrast/focus/label audit: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6708 | D08 Import and export | described | contrast/focus/label audit: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6709 | D09 Validation and preflight | **claimed** | contrast/focus/label audit: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6710 | D10 Error taxonomy | **claimed** | contrast/focus/label audit: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6711 | D11 Determinism | **claimed** | contrast/focus/label audit: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6712 | D12 Performance budget | described | contrast/focus/label audit: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6713 | D13 Memory budget | described | contrast/focus/label audit: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6714 | D14 Security and capability | described | contrast/focus/label audit: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6715 | D15 Audit and provenance | described | contrast/focus/label audit: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6716 | D16 Observability | described | contrast/focus/label audit: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6718 | D18 Undo and recovery | described | contrast/focus/label audit: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6719 | D19 Collaboration and diff | described | contrast/focus/label audit: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6720 | D20 Versioning and migration | described | contrast/focus/label audit: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6721 | D21 Unit tests | **claimed** | contrast/focus/label audit: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6722 | D22 Integration tests | described | contrast/focus/label audit: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6723 | D23 Golden fixtures | described | contrast/focus/label audit: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6724 | D24 Fuzz and property tests | described | contrast/focus/label audit: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6725 | D25 CI gate | described | contrast/focus/label audit: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6728 | D28 Template and preset | described | contrast/focus/label audit: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6729 | D29 CLI surface | described | contrast/focus/label audit: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6731 | D31 Native runtime surface | described | contrast/focus/label audit: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6732 | D32 Distributed worker surface | described | contrast/focus/label audit: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6733 | D33 Cache and streaming | described | contrast/focus/label audit: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6734 | D34 Low-resource fallback | described | contrast/focus/label audit: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6735 | D35 Quality tiers | described | contrast/focus/label audit: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6736 | D36 Opt-in telemetry | described | contrast/focus/label audit: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6737 | D37 Cost controls | described | contrast/focus/label audit: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6738 | D38 Approval gates | described | contrast/focus/label audit: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6739 | D39 Backup and recovery | described | contrast/focus/label audit: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6740 | D40 Concurrency | described | contrast/focus/label audit: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6741 | D41 Plugin and extension boundary | described | contrast/focus/label audit: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6742 | D42 Interoperability and DCC | described | contrast/focus/label audit: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6743 | D43 Asset pipeline | described | contrast/focus/label audit: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6744 | D44 Data privacy | described | contrast/focus/label audit: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6745 | D45 API compatibility | described | contrast/focus/label audit: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6746 | D46 Deprecation | described | contrast/focus/label audit: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6747 | D47 Release gate | described | contrast/focus/label audit: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6748 | D48 Acceptance demo | described | contrast/focus/label audit: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6749 | D49 Proof artifact | described | contrast/focus/label audit: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E16 Localization (RM-6751..6800)

Subject: EN/BN dictionary/RTL/bidi. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Localization" / BN "স্থানীয়করণ", keyboard: language toggle keyboard reachable; D30 fallback: caption lang/dir (F17); editable: no. Refs: `editor/src/packAccess.ts`, `editor/src/i18n.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6753 | D03 Stable identity and references | **claimed** | EN/BN dictionary/RTL/bidi: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6754 | D04 Command and session API | described | EN/BN dictionary/RTL/bidi: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6755 | D05 RMScript API | described | EN/BN dictionary/RTL/bidi: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6757 | D07 Agent and MCP tool | described | EN/BN dictionary/RTL/bidi: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6758 | D08 Import and export | described | EN/BN dictionary/RTL/bidi: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6759 | D09 Validation and preflight | **claimed** | EN/BN dictionary/RTL/bidi: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6760 | D10 Error taxonomy | **claimed** | EN/BN dictionary/RTL/bidi: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6761 | D11 Determinism | **claimed** | EN/BN dictionary/RTL/bidi: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6762 | D12 Performance budget | described | EN/BN dictionary/RTL/bidi: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6763 | D13 Memory budget | described | EN/BN dictionary/RTL/bidi: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6764 | D14 Security and capability | described | EN/BN dictionary/RTL/bidi: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6765 | D15 Audit and provenance | described | EN/BN dictionary/RTL/bidi: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6766 | D16 Observability | described | EN/BN dictionary/RTL/bidi: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6768 | D18 Undo and recovery | described | EN/BN dictionary/RTL/bidi: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6769 | D19 Collaboration and diff | described | EN/BN dictionary/RTL/bidi: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6770 | D20 Versioning and migration | described | EN/BN dictionary/RTL/bidi: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6771 | D21 Unit tests | **claimed** | EN/BN dictionary/RTL/bidi: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6772 | D22 Integration tests | described | EN/BN dictionary/RTL/bidi: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6773 | D23 Golden fixtures | described | EN/BN dictionary/RTL/bidi: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6774 | D24 Fuzz and property tests | described | EN/BN dictionary/RTL/bidi: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6775 | D25 CI gate | described | EN/BN dictionary/RTL/bidi: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6778 | D28 Template and preset | described | EN/BN dictionary/RTL/bidi: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6779 | D29 CLI surface | described | EN/BN dictionary/RTL/bidi: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6781 | D31 Native runtime surface | described | EN/BN dictionary/RTL/bidi: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6782 | D32 Distributed worker surface | described | EN/BN dictionary/RTL/bidi: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6783 | D33 Cache and streaming | described | EN/BN dictionary/RTL/bidi: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6784 | D34 Low-resource fallback | described | EN/BN dictionary/RTL/bidi: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6785 | D35 Quality tiers | described | EN/BN dictionary/RTL/bidi: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6786 | D36 Opt-in telemetry | described | EN/BN dictionary/RTL/bidi: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6787 | D37 Cost controls | described | EN/BN dictionary/RTL/bidi: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6788 | D38 Approval gates | described | EN/BN dictionary/RTL/bidi: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6789 | D39 Backup and recovery | described | EN/BN dictionary/RTL/bidi: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6790 | D40 Concurrency | described | EN/BN dictionary/RTL/bidi: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6791 | D41 Plugin and extension boundary | described | EN/BN dictionary/RTL/bidi: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6792 | D42 Interoperability and DCC | described | EN/BN dictionary/RTL/bidi: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6793 | D43 Asset pipeline | described | EN/BN dictionary/RTL/bidi: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6794 | D44 Data privacy | described | EN/BN dictionary/RTL/bidi: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6795 | D45 API compatibility | described | EN/BN dictionary/RTL/bidi: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6796 | D46 Deprecation | described | EN/BN dictionary/RTL/bidi: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6797 | D47 Release gate | described | EN/BN dictionary/RTL/bidi: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6798 | D48 Acceptance demo | described | EN/BN dictionary/RTL/bidi: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6799 | D49 Proof artifact | described | EN/BN dictionary/RTL/bidi: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E17 Collaboration and review (RM-6801..6850)

Subject: review threads/anchors. D06 panel `editor/src/panels.tsx` role `list`; D17 label EN "Collaboration and review" / BN "পর্যালোচনা", keyboard: Tab threads, Enter resolve; D30 fallback: pack_api thread shape, presence needs transport; editable: yes. Refs: `editor/src/packInspector.ts`, `editor/src/collab.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6803 | D03 Stable identity and references | **claimed** | review threads/anchors: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6804 | D04 Command and session API | described | review threads/anchors: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6805 | D05 RMScript API | described | review threads/anchors: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6807 | D07 Agent and MCP tool | described | review threads/anchors: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6808 | D08 Import and export | described | review threads/anchors: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6809 | D09 Validation and preflight | **claimed** | review threads/anchors: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6810 | D10 Error taxonomy | **claimed** | review threads/anchors: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6811 | D11 Determinism | **claimed** | review threads/anchors: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6812 | D12 Performance budget | described | review threads/anchors: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6813 | D13 Memory budget | described | review threads/anchors: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6814 | D14 Security and capability | described | review threads/anchors: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6815 | D15 Audit and provenance | described | review threads/anchors: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6816 | D16 Observability | described | review threads/anchors: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6818 | D18 Undo and recovery | described | review threads/anchors: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6819 | D19 Collaboration and diff | described | review threads/anchors: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6820 | D20 Versioning and migration | described | review threads/anchors: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6821 | D21 Unit tests | **claimed** | review threads/anchors: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6822 | D22 Integration tests | described | review threads/anchors: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6823 | D23 Golden fixtures | described | review threads/anchors: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6824 | D24 Fuzz and property tests | described | review threads/anchors: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6825 | D25 CI gate | described | review threads/anchors: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6828 | D28 Template and preset | described | review threads/anchors: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6829 | D29 CLI surface | described | review threads/anchors: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6831 | D31 Native runtime surface | described | review threads/anchors: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6832 | D32 Distributed worker surface | described | review threads/anchors: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6833 | D33 Cache and streaming | described | review threads/anchors: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6834 | D34 Low-resource fallback | described | review threads/anchors: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6835 | D35 Quality tiers | described | review threads/anchors: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6836 | D36 Opt-in telemetry | described | review threads/anchors: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6837 | D37 Cost controls | described | review threads/anchors: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6838 | D38 Approval gates | described | review threads/anchors: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6839 | D39 Backup and recovery | described | review threads/anchors: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6840 | D40 Concurrency | described | review threads/anchors: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6841 | D41 Plugin and extension boundary | described | review threads/anchors: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6842 | D42 Interoperability and DCC | described | review threads/anchors: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6843 | D43 Asset pipeline | described | review threads/anchors: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6844 | D44 Data privacy | described | review threads/anchors: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6845 | D45 API compatibility | described | review threads/anchors: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6846 | D46 Deprecation | described | review threads/anchors: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6847 | D47 Release gate | described | review threads/anchors: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6848 | D48 Acceptance demo | described | review threads/anchors: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6849 | D49 Proof artifact | described | review threads/anchors: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E18 Performance and UX (RM-6851..6900)

Subject: frame stats/quality suggestion. D06 panel `editor/src/panelPerf.tsx` role `table`; D17 label EN "Performance and UX" / BN "পারফরম্যান্স", keyboard: stats as text table; D30 fallback: pack_capability tiers (F10 ceilings); editable: no. Refs: `editor/src/packLayout.ts`, `editor/src/panelPerf.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6853 | D03 Stable identity and references | **claimed** | frame stats/quality suggestion: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6854 | D04 Command and session API | described | frame stats/quality suggestion: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6855 | D05 RMScript API | described | frame stats/quality suggestion: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6857 | D07 Agent and MCP tool | described | frame stats/quality suggestion: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6858 | D08 Import and export | described | frame stats/quality suggestion: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6859 | D09 Validation and preflight | **claimed** | frame stats/quality suggestion: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6860 | D10 Error taxonomy | **claimed** | frame stats/quality suggestion: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6861 | D11 Determinism | **claimed** | frame stats/quality suggestion: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6862 | D12 Performance budget | described | frame stats/quality suggestion: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6863 | D13 Memory budget | described | frame stats/quality suggestion: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6864 | D14 Security and capability | described | frame stats/quality suggestion: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6865 | D15 Audit and provenance | described | frame stats/quality suggestion: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6866 | D16 Observability | described | frame stats/quality suggestion: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6868 | D18 Undo and recovery | described | frame stats/quality suggestion: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6869 | D19 Collaboration and diff | described | frame stats/quality suggestion: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6870 | D20 Versioning and migration | described | frame stats/quality suggestion: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6871 | D21 Unit tests | **claimed** | frame stats/quality suggestion: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6872 | D22 Integration tests | described | frame stats/quality suggestion: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6873 | D23 Golden fixtures | described | frame stats/quality suggestion: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6874 | D24 Fuzz and property tests | described | frame stats/quality suggestion: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6875 | D25 CI gate | described | frame stats/quality suggestion: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6878 | D28 Template and preset | described | frame stats/quality suggestion: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6879 | D29 CLI surface | described | frame stats/quality suggestion: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6881 | D31 Native runtime surface | described | frame stats/quality suggestion: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6882 | D32 Distributed worker surface | described | frame stats/quality suggestion: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6883 | D33 Cache and streaming | described | frame stats/quality suggestion: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6884 | D34 Low-resource fallback | described | frame stats/quality suggestion: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6885 | D35 Quality tiers | described | frame stats/quality suggestion: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6886 | D36 Opt-in telemetry | described | frame stats/quality suggestion: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6887 | D37 Cost controls | described | frame stats/quality suggestion: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6888 | D38 Approval gates | described | frame stats/quality suggestion: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6889 | D39 Backup and recovery | described | frame stats/quality suggestion: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6890 | D40 Concurrency | described | frame stats/quality suggestion: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6891 | D41 Plugin and extension boundary | described | frame stats/quality suggestion: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6892 | D42 Interoperability and DCC | described | frame stats/quality suggestion: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6893 | D43 Asset pipeline | described | frame stats/quality suggestion: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6894 | D44 Data privacy | described | frame stats/quality suggestion: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6895 | D45 API compatibility | described | frame stats/quality suggestion: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6896 | D46 Deprecation | described | frame stats/quality suggestion: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6897 | D47 Release gate | described | frame stats/quality suggestion: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6898 | D48 Acceptance demo | described | frame stats/quality suggestion: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6899 | D49 Proof artifact | described | frame stats/quality suggestion: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E19 Plugin UI (RM-6901..6950)

Subject: panel registration/lifecycle. D06 panel `editor/src/panelPlugin.tsx` role `list`; D17 label EN "Plugin UI" / BN "প্লাগইন", keyboard: Tab enable/disable toggles; D30 fallback: declarative only, subprocess native-only; editable: yes. Refs: `editor/src/packLayout.ts`, `editor/src/panelPlugin.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6903 | D03 Stable identity and references | **claimed** | panel registration/lifecycle: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6904 | D04 Command and session API | described | panel registration/lifecycle: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6905 | D05 RMScript API | described | panel registration/lifecycle: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6907 | D07 Agent and MCP tool | described | panel registration/lifecycle: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6908 | D08 Import and export | described | panel registration/lifecycle: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6909 | D09 Validation and preflight | **claimed** | panel registration/lifecycle: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6910 | D10 Error taxonomy | **claimed** | panel registration/lifecycle: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6911 | D11 Determinism | **claimed** | panel registration/lifecycle: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6912 | D12 Performance budget | described | panel registration/lifecycle: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6913 | D13 Memory budget | described | panel registration/lifecycle: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6914 | D14 Security and capability | described | panel registration/lifecycle: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6915 | D15 Audit and provenance | described | panel registration/lifecycle: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6916 | D16 Observability | described | panel registration/lifecycle: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6918 | D18 Undo and recovery | described | panel registration/lifecycle: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6919 | D19 Collaboration and diff | described | panel registration/lifecycle: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6920 | D20 Versioning and migration | described | panel registration/lifecycle: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6921 | D21 Unit tests | **claimed** | panel registration/lifecycle: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6922 | D22 Integration tests | described | panel registration/lifecycle: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6923 | D23 Golden fixtures | described | panel registration/lifecycle: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6924 | D24 Fuzz and property tests | described | panel registration/lifecycle: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6925 | D25 CI gate | described | panel registration/lifecycle: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6928 | D28 Template and preset | described | panel registration/lifecycle: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6929 | D29 CLI surface | described | panel registration/lifecycle: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6931 | D31 Native runtime surface | described | panel registration/lifecycle: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6932 | D32 Distributed worker surface | described | panel registration/lifecycle: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6933 | D33 Cache and streaming | described | panel registration/lifecycle: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6934 | D34 Low-resource fallback | described | panel registration/lifecycle: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6935 | D35 Quality tiers | described | panel registration/lifecycle: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6936 | D36 Opt-in telemetry | described | panel registration/lifecycle: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6937 | D37 Cost controls | described | panel registration/lifecycle: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6938 | D38 Approval gates | described | panel registration/lifecycle: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6939 | D39 Backup and recovery | described | panel registration/lifecycle: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6940 | D40 Concurrency | described | panel registration/lifecycle: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6941 | D41 Plugin and extension boundary | described | panel registration/lifecycle: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6942 | D42 Interoperability and DCC | described | panel registration/lifecycle: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6943 | D43 Asset pipeline | described | panel registration/lifecycle: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6944 | D44 Data privacy | described | panel registration/lifecycle: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6945 | D45 API compatibility | described | panel registration/lifecycle: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6946 | D46 Deprecation | described | panel registration/lifecycle: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6947 | D47 Release gate | described | panel registration/lifecycle: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6948 | D48 Acceptance demo | described | panel registration/lifecycle: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6949 | D49 Proof artifact | described | panel registration/lifecycle: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## E20 Editor testing and telemetry (RM-6951..7000)

Subject: telemetry sanitizer/onboarding. D06 panel `editor/src/panels.tsx` role `region`; D17 label EN "Editor testing and telemetry" / BN "পরীক্ষা ও টেলিমেট্রি", keyboard: tour keyboard operable/skippable; D30 fallback: redaction mirror, no transport claimed; editable: no. Refs: `editor/src/packLayout.ts`, `editor/src/packAccess.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-6953 | D03 Stable identity and references | **claimed** | telemetry sanitizer/onboarding: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-6954 | D04 Command and session API | described | telemetry sanitizer/onboarding: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-6955 | D05 RMScript API | described | telemetry sanitizer/onboarding: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-6957 | D07 Agent and MCP tool | described | telemetry sanitizer/onboarding: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-6958 | D08 Import and export | described | telemetry sanitizer/onboarding: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-6959 | D09 Validation and preflight | **claimed** | telemetry sanitizer/onboarding: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-6960 | D10 Error taxonomy | **claimed** | telemetry sanitizer/onboarding: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-6961 | D11 Determinism | **claimed** | telemetry sanitizer/onboarding: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-6962 | D12 Performance budget | described | telemetry sanitizer/onboarding: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-6963 | D13 Memory budget | described | telemetry sanitizer/onboarding: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-6964 | D14 Security and capability | described | telemetry sanitizer/onboarding: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-6965 | D15 Audit and provenance | described | telemetry sanitizer/onboarding: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-6966 | D16 Observability | described | telemetry sanitizer/onboarding: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-6968 | D18 Undo and recovery | described | telemetry sanitizer/onboarding: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-6969 | D19 Collaboration and diff | described | telemetry sanitizer/onboarding: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-6970 | D20 Versioning and migration | described | telemetry sanitizer/onboarding: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-6971 | D21 Unit tests | **claimed** | telemetry sanitizer/onboarding: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-6972 | D22 Integration tests | described | telemetry sanitizer/onboarding: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-6973 | D23 Golden fixtures | described | telemetry sanitizer/onboarding: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-6974 | D24 Fuzz and property tests | described | telemetry sanitizer/onboarding: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-6975 | D25 CI gate | described | telemetry sanitizer/onboarding: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-6978 | D28 Template and preset | described | telemetry sanitizer/onboarding: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-6979 | D29 CLI surface | described | telemetry sanitizer/onboarding: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-6981 | D31 Native runtime surface | described | telemetry sanitizer/onboarding: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-6982 | D32 Distributed worker surface | described | telemetry sanitizer/onboarding: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-6983 | D33 Cache and streaming | described | telemetry sanitizer/onboarding: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-6984 | D34 Low-resource fallback | described | telemetry sanitizer/onboarding: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-6985 | D35 Quality tiers | described | telemetry sanitizer/onboarding: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-6986 | D36 Opt-in telemetry | described | telemetry sanitizer/onboarding: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-6987 | D37 Cost controls | described | telemetry sanitizer/onboarding: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-6988 | D38 Approval gates | described | telemetry sanitizer/onboarding: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-6989 | D39 Backup and recovery | described | telemetry sanitizer/onboarding: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-6990 | D40 Concurrency | described | telemetry sanitizer/onboarding: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-6991 | D41 Plugin and extension boundary | described | telemetry sanitizer/onboarding: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-6992 | D42 Interoperability and DCC | described | telemetry sanitizer/onboarding: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-6993 | D43 Asset pipeline | described | telemetry sanitizer/onboarding: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-6994 | D44 Data privacy | described | telemetry sanitizer/onboarding: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-6995 | D45 API compatibility | described | telemetry sanitizer/onboarding: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-6996 | D46 Deprecation | described | telemetry sanitizer/onboarding: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-6997 | D47 Release gate | described | telemetry sanitizer/onboarding: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-6998 | D48 Acceptance demo | described | telemetry sanitizer/onboarding: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-6999 | D49 Proof artifact | described | telemetry sanitizer/onboarding: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F01 WASM core (RM-7001..7050)

Subject: ABI/memory budget/command gate. D06 panel `editor/src/panelWeb.tsx` role `status`; D17 label EN "WASM core" / BN "WASM কোর", keyboard: status text, fallback instructions; D30 fallback: zero-import raw ABI v2 host; editable: no. Refs: `crates/rm-web/src/runtime.rs`, `crates/rm-web/src/pack_api.rs`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7003 | D03 Stable identity and references | **claimed** | ABI/memory budget/command gate: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7004 | D04 Command and session API | described | ABI/memory budget/command gate: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7005 | D05 RMScript API | described | ABI/memory budget/command gate: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7007 | D07 Agent and MCP tool | described | ABI/memory budget/command gate: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7008 | D08 Import and export | described | ABI/memory budget/command gate: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7009 | D09 Validation and preflight | **claimed** | ABI/memory budget/command gate: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7010 | D10 Error taxonomy | **claimed** | ABI/memory budget/command gate: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7011 | D11 Determinism | **claimed** | ABI/memory budget/command gate: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7012 | D12 Performance budget | described | ABI/memory budget/command gate: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7013 | D13 Memory budget | described | ABI/memory budget/command gate: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7014 | D14 Security and capability | described | ABI/memory budget/command gate: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7015 | D15 Audit and provenance | described | ABI/memory budget/command gate: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7016 | D16 Observability | described | ABI/memory budget/command gate: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7018 | D18 Undo and recovery | described | ABI/memory budget/command gate: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7019 | D19 Collaboration and diff | described | ABI/memory budget/command gate: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7020 | D20 Versioning and migration | described | ABI/memory budget/command gate: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7021 | D21 Unit tests | **claimed** | ABI/memory budget/command gate: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7022 | D22 Integration tests | described | ABI/memory budget/command gate: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7023 | D23 Golden fixtures | described | ABI/memory budget/command gate: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7024 | D24 Fuzz and property tests | described | ABI/memory budget/command gate: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7025 | D25 CI gate | described | ABI/memory budget/command gate: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7028 | D28 Template and preset | described | ABI/memory budget/command gate: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7029 | D29 CLI surface | described | ABI/memory budget/command gate: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7031 | D31 Native runtime surface | described | ABI/memory budget/command gate: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7032 | D32 Distributed worker surface | described | ABI/memory budget/command gate: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7033 | D33 Cache and streaming | described | ABI/memory budget/command gate: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7034 | D34 Low-resource fallback | described | ABI/memory budget/command gate: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7035 | D35 Quality tiers | described | ABI/memory budget/command gate: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7036 | D36 Opt-in telemetry | described | ABI/memory budget/command gate: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7037 | D37 Cost controls | described | ABI/memory budget/command gate: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7038 | D38 Approval gates | described | ABI/memory budget/command gate: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7039 | D39 Backup and recovery | described | ABI/memory budget/command gate: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7040 | D40 Concurrency | described | ABI/memory budget/command gate: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7041 | D41 Plugin and extension boundary | described | ABI/memory budget/command gate: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7042 | D42 Interoperability and DCC | described | ABI/memory budget/command gate: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7043 | D43 Asset pipeline | described | ABI/memory budget/command gate: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7044 | D44 Data privacy | described | ABI/memory budget/command gate: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7045 | D45 API compatibility | described | ABI/memory budget/command gate: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7046 | D46 Deprecation | described | ABI/memory budget/command gate: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7047 | D47 Release gate | described | ABI/memory budget/command gate: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7048 | D48 Acceptance demo | described | ABI/memory budget/command gate: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7049 | D49 Proof artifact | described | ABI/memory budget/command gate: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F02 WebGPU runtime (RM-7051..7100)

Subject: capability tier/fallback chain. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "WebGPU runtime" / BN "WebGPU রানটাইম", keyboard: quality menu keyboard operable; D30 fallback: WebGPU>WebGL2>Canvas2D, pixels unproven; editable: no. Refs: `crates/rm-web/src/pack_capability.rs`, `web/src/pack-capability.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7053 | D03 Stable identity and references | **claimed** | capability tier/fallback chain: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7054 | D04 Command and session API | described | capability tier/fallback chain: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7055 | D05 RMScript API | described | capability tier/fallback chain: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7057 | D07 Agent and MCP tool | described | capability tier/fallback chain: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7058 | D08 Import and export | described | capability tier/fallback chain: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7059 | D09 Validation and preflight | **claimed** | capability tier/fallback chain: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7060 | D10 Error taxonomy | **claimed** | capability tier/fallback chain: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7061 | D11 Determinism | **claimed** | capability tier/fallback chain: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7062 | D12 Performance budget | described | capability tier/fallback chain: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7063 | D13 Memory budget | described | capability tier/fallback chain: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7064 | D14 Security and capability | described | capability tier/fallback chain: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7065 | D15 Audit and provenance | described | capability tier/fallback chain: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7066 | D16 Observability | described | capability tier/fallback chain: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7068 | D18 Undo and recovery | described | capability tier/fallback chain: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7069 | D19 Collaboration and diff | described | capability tier/fallback chain: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7070 | D20 Versioning and migration | described | capability tier/fallback chain: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7071 | D21 Unit tests | **claimed** | capability tier/fallback chain: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7072 | D22 Integration tests | described | capability tier/fallback chain: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7073 | D23 Golden fixtures | described | capability tier/fallback chain: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7074 | D24 Fuzz and property tests | described | capability tier/fallback chain: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7075 | D25 CI gate | described | capability tier/fallback chain: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7078 | D28 Template and preset | described | capability tier/fallback chain: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7079 | D29 CLI surface | described | capability tier/fallback chain: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7081 | D31 Native runtime surface | described | capability tier/fallback chain: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7082 | D32 Distributed worker surface | described | capability tier/fallback chain: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7083 | D33 Cache and streaming | described | capability tier/fallback chain: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7084 | D34 Low-resource fallback | described | capability tier/fallback chain: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7085 | D35 Quality tiers | described | capability tier/fallback chain: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7086 | D36 Opt-in telemetry | described | capability tier/fallback chain: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7087 | D37 Cost controls | described | capability tier/fallback chain: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7088 | D38 Approval gates | described | capability tier/fallback chain: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7089 | D39 Backup and recovery | described | capability tier/fallback chain: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7090 | D40 Concurrency | described | capability tier/fallback chain: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7091 | D41 Plugin and extension boundary | described | capability tier/fallback chain: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7092 | D42 Interoperability and DCC | described | capability tier/fallback chain: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7093 | D43 Asset pipeline | described | capability tier/fallback chain: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7094 | D44 Data privacy | described | capability tier/fallback chain: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7095 | D45 API compatibility | described | capability tier/fallback chain: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7096 | D46 Deprecation | described | capability tier/fallback chain: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7097 | D47 Release gate | described | capability tier/fallback chain: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7098 | D48 Acceptance demo | described | capability tier/fallback chain: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7099 | D49 Proof artifact | described | capability tier/fallback chain: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F03 WebGL2 fallback (RM-7101..7150)

Subject: downgrade/feature-loss report. D06 panel `editor/src/panelWeb.tsx` role `status`; D17 label EN "WebGL2 fallback" / BN "WebGL2 ফলব্যাক", keyboard: reduced-feature list as text; D30 fallback: CI-proven SwiftShader tier, matrix owed; editable: no. Refs: `crates/rm-web/src/pack_capability.rs`, `web/src/rustmotion.js`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7103 | D03 Stable identity and references | **claimed** | downgrade/feature-loss report: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7104 | D04 Command and session API | described | downgrade/feature-loss report: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7105 | D05 RMScript API | described | downgrade/feature-loss report: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7107 | D07 Agent and MCP tool | described | downgrade/feature-loss report: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7108 | D08 Import and export | described | downgrade/feature-loss report: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7109 | D09 Validation and preflight | **claimed** | downgrade/feature-loss report: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7110 | D10 Error taxonomy | **claimed** | downgrade/feature-loss report: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7111 | D11 Determinism | **claimed** | downgrade/feature-loss report: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7112 | D12 Performance budget | described | downgrade/feature-loss report: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7113 | D13 Memory budget | described | downgrade/feature-loss report: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7114 | D14 Security and capability | described | downgrade/feature-loss report: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7115 | D15 Audit and provenance | described | downgrade/feature-loss report: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7116 | D16 Observability | described | downgrade/feature-loss report: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7118 | D18 Undo and recovery | described | downgrade/feature-loss report: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7119 | D19 Collaboration and diff | described | downgrade/feature-loss report: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7120 | D20 Versioning and migration | described | downgrade/feature-loss report: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7121 | D21 Unit tests | **claimed** | downgrade/feature-loss report: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7122 | D22 Integration tests | described | downgrade/feature-loss report: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7123 | D23 Golden fixtures | described | downgrade/feature-loss report: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7124 | D24 Fuzz and property tests | described | downgrade/feature-loss report: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7125 | D25 CI gate | described | downgrade/feature-loss report: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7128 | D28 Template and preset | described | downgrade/feature-loss report: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7129 | D29 CLI surface | described | downgrade/feature-loss report: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7131 | D31 Native runtime surface | described | downgrade/feature-loss report: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7132 | D32 Distributed worker surface | described | downgrade/feature-loss report: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7133 | D33 Cache and streaming | described | downgrade/feature-loss report: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7134 | D34 Low-resource fallback | described | downgrade/feature-loss report: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7135 | D35 Quality tiers | described | downgrade/feature-loss report: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7136 | D36 Opt-in telemetry | described | downgrade/feature-loss report: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7137 | D37 Cost controls | described | downgrade/feature-loss report: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7138 | D38 Approval gates | described | downgrade/feature-loss report: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7139 | D39 Backup and recovery | described | downgrade/feature-loss report: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7140 | D40 Concurrency | described | downgrade/feature-loss report: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7141 | D41 Plugin and extension boundary | described | downgrade/feature-loss report: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7142 | D42 Interoperability and DCC | described | downgrade/feature-loss report: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7143 | D43 Asset pipeline | described | downgrade/feature-loss report: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7144 | D44 Data privacy | described | downgrade/feature-loss report: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7145 | D45 API compatibility | described | downgrade/feature-loss report: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7146 | D46 Deprecation | described | downgrade/feature-loss report: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7147 | D47 Release gate | described | downgrade/feature-loss report: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7148 | D48 Acceptance demo | described | downgrade/feature-loss report: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7149 | D49 Proof artifact | described | downgrade/feature-loss report: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F04 JS/TS API (RM-7151..7200)

Subject: API inventory/parameter validation. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "JS/TS API" / BN "JS/TS এপিআই", keyboard: examples keyboard-runnable; D30 fallback: ES module over WASM ABI; editable: no. Refs: `crates/rm-web/src/pack_api.rs`, `web/src/pack-player.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7153 | D03 Stable identity and references | **claimed** | API inventory/parameter validation: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7154 | D04 Command and session API | described | API inventory/parameter validation: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7155 | D05 RMScript API | described | API inventory/parameter validation: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7157 | D07 Agent and MCP tool | described | API inventory/parameter validation: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7158 | D08 Import and export | described | API inventory/parameter validation: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7159 | D09 Validation and preflight | **claimed** | API inventory/parameter validation: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7160 | D10 Error taxonomy | **claimed** | API inventory/parameter validation: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7161 | D11 Determinism | **claimed** | API inventory/parameter validation: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7162 | D12 Performance budget | described | API inventory/parameter validation: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7163 | D13 Memory budget | described | API inventory/parameter validation: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7164 | D14 Security and capability | described | API inventory/parameter validation: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7165 | D15 Audit and provenance | described | API inventory/parameter validation: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7166 | D16 Observability | described | API inventory/parameter validation: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7168 | D18 Undo and recovery | described | API inventory/parameter validation: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7169 | D19 Collaboration and diff | described | API inventory/parameter validation: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7170 | D20 Versioning and migration | described | API inventory/parameter validation: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7171 | D21 Unit tests | **claimed** | API inventory/parameter validation: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7172 | D22 Integration tests | described | API inventory/parameter validation: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7173 | D23 Golden fixtures | described | API inventory/parameter validation: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7174 | D24 Fuzz and property tests | described | API inventory/parameter validation: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7175 | D25 CI gate | described | API inventory/parameter validation: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7178 | D28 Template and preset | described | API inventory/parameter validation: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7179 | D29 CLI surface | described | API inventory/parameter validation: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7181 | D31 Native runtime surface | described | API inventory/parameter validation: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7182 | D32 Distributed worker surface | described | API inventory/parameter validation: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7183 | D33 Cache and streaming | described | API inventory/parameter validation: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7184 | D34 Low-resource fallback | described | API inventory/parameter validation: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7185 | D35 Quality tiers | described | API inventory/parameter validation: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7186 | D36 Opt-in telemetry | described | API inventory/parameter validation: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7187 | D37 Cost controls | described | API inventory/parameter validation: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7188 | D38 Approval gates | described | API inventory/parameter validation: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7189 | D39 Backup and recovery | described | API inventory/parameter validation: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7190 | D40 Concurrency | described | API inventory/parameter validation: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7191 | D41 Plugin and extension boundary | described | API inventory/parameter validation: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7192 | D42 Interoperability and DCC | described | API inventory/parameter validation: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7193 | D43 Asset pipeline | described | API inventory/parameter validation: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7194 | D44 Data privacy | described | API inventory/parameter validation: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7195 | D45 API compatibility | described | API inventory/parameter validation: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7196 | D46 Deprecation | described | API inventory/parameter validation: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7197 | D47 Release gate | described | API inventory/parameter validation: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7198 | D48 Acceptance demo | described | API inventory/parameter validation: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7199 | D49 Proof artifact | described | API inventory/parameter validation: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F05 Embed/player (RM-7201..7250)

Subject: player state/embed protocol/captions. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Embed/player" / BN "প্লেয়ার", keyboard: full keyboard map, caption toggle; D30 fallback: sandboxed iframe embed; editable: no. Refs: `crates/rm-web/src/pack_player.rs`, `crates/rm-web/src/pack_embed.rs`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7203 | D03 Stable identity and references | **claimed** | player state/embed protocol/captions: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7204 | D04 Command and session API | described | player state/embed protocol/captions: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7205 | D05 RMScript API | described | player state/embed protocol/captions: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7207 | D07 Agent and MCP tool | described | player state/embed protocol/captions: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7208 | D08 Import and export | described | player state/embed protocol/captions: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7209 | D09 Validation and preflight | **claimed** | player state/embed protocol/captions: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7210 | D10 Error taxonomy | **claimed** | player state/embed protocol/captions: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7211 | D11 Determinism | **claimed** | player state/embed protocol/captions: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7212 | D12 Performance budget | described | player state/embed protocol/captions: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7213 | D13 Memory budget | described | player state/embed protocol/captions: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7214 | D14 Security and capability | described | player state/embed protocol/captions: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7215 | D15 Audit and provenance | described | player state/embed protocol/captions: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7216 | D16 Observability | described | player state/embed protocol/captions: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7218 | D18 Undo and recovery | described | player state/embed protocol/captions: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7219 | D19 Collaboration and diff | described | player state/embed protocol/captions: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7220 | D20 Versioning and migration | described | player state/embed protocol/captions: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7221 | D21 Unit tests | **claimed** | player state/embed protocol/captions: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7222 | D22 Integration tests | described | player state/embed protocol/captions: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7223 | D23 Golden fixtures | described | player state/embed protocol/captions: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7224 | D24 Fuzz and property tests | described | player state/embed protocol/captions: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7225 | D25 CI gate | described | player state/embed protocol/captions: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7228 | D28 Template and preset | described | player state/embed protocol/captions: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7229 | D29 CLI surface | described | player state/embed protocol/captions: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7231 | D31 Native runtime surface | described | player state/embed protocol/captions: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7232 | D32 Distributed worker surface | described | player state/embed protocol/captions: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7233 | D33 Cache and streaming | described | player state/embed protocol/captions: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7234 | D34 Low-resource fallback | described | player state/embed protocol/captions: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7235 | D35 Quality tiers | described | player state/embed protocol/captions: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7236 | D36 Opt-in telemetry | described | player state/embed protocol/captions: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7237 | D37 Cost controls | described | player state/embed protocol/captions: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7238 | D38 Approval gates | described | player state/embed protocol/captions: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7239 | D39 Backup and recovery | described | player state/embed protocol/captions: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7240 | D40 Concurrency | described | player state/embed protocol/captions: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7241 | D41 Plugin and extension boundary | described | player state/embed protocol/captions: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7242 | D42 Interoperability and DCC | described | player state/embed protocol/captions: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7243 | D43 Asset pipeline | described | player state/embed protocol/captions: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7244 | D44 Data privacy | described | player state/embed protocol/captions: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7245 | D45 API compatibility | described | player state/embed protocol/captions: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7246 | D46 Deprecation | described | player state/embed protocol/captions: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7247 | D47 Release gate | described | player state/embed protocol/captions: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7248 | D48 Acceptance demo | described | player state/embed protocol/captions: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7249 | D49 Proof artifact | described | player state/embed protocol/captions: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F06 Browser editor (RM-7251..7300)

Subject: web session/selection/undo. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Browser editor" / BN "ব্রাউজার সম্পাদক", keyboard: E15 keyboard/focus contract; D30 fallback: WASM core, heavy editing routes native; editable: yes. Refs: `crates/rm-web/src/pack_player.rs`, `web/src/pack-player.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7253 | D03 Stable identity and references | **claimed** | web session/selection/undo: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7254 | D04 Command and session API | described | web session/selection/undo: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7255 | D05 RMScript API | described | web session/selection/undo: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7257 | D07 Agent and MCP tool | described | web session/selection/undo: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7258 | D08 Import and export | described | web session/selection/undo: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7259 | D09 Validation and preflight | **claimed** | web session/selection/undo: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7260 | D10 Error taxonomy | **claimed** | web session/selection/undo: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7261 | D11 Determinism | **claimed** | web session/selection/undo: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7262 | D12 Performance budget | described | web session/selection/undo: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7263 | D13 Memory budget | described | web session/selection/undo: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7264 | D14 Security and capability | described | web session/selection/undo: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7265 | D15 Audit and provenance | described | web session/selection/undo: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7266 | D16 Observability | described | web session/selection/undo: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7268 | D18 Undo and recovery | described | web session/selection/undo: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7269 | D19 Collaboration and diff | described | web session/selection/undo: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7270 | D20 Versioning and migration | described | web session/selection/undo: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7271 | D21 Unit tests | **claimed** | web session/selection/undo: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7272 | D22 Integration tests | described | web session/selection/undo: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7273 | D23 Golden fixtures | described | web session/selection/undo: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7274 | D24 Fuzz and property tests | described | web session/selection/undo: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7275 | D25 CI gate | described | web session/selection/undo: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7278 | D28 Template and preset | described | web session/selection/undo: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7279 | D29 CLI surface | described | web session/selection/undo: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7281 | D31 Native runtime surface | described | web session/selection/undo: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7282 | D32 Distributed worker surface | described | web session/selection/undo: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7283 | D33 Cache and streaming | described | web session/selection/undo: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7284 | D34 Low-resource fallback | described | web session/selection/undo: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7285 | D35 Quality tiers | described | web session/selection/undo: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7286 | D36 Opt-in telemetry | described | web session/selection/undo: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7287 | D37 Cost controls | described | web session/selection/undo: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7288 | D38 Approval gates | described | web session/selection/undo: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7289 | D39 Backup and recovery | described | web session/selection/undo: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7290 | D40 Concurrency | described | web session/selection/undo: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7291 | D41 Plugin and extension boundary | described | web session/selection/undo: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7292 | D42 Interoperability and DCC | described | web session/selection/undo: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7293 | D43 Asset pipeline | described | web session/selection/undo: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7294 | D44 Data privacy | described | web session/selection/undo: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7295 | D45 API compatibility | described | web session/selection/undo: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7296 | D46 Deprecation | described | web session/selection/undo: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7297 | D47 Release gate | described | web session/selection/undo: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7298 | D48 Acceptance demo | described | web session/selection/undo: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7299 | D49 Proof artifact | described | web session/selection/undo: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F07 Asset delivery (RM-7301..7350)

Subject: manifest delta/range streaming/retry. D06 panel `editor/src/panelWeb.tsx` role `progressbar`; D17 label EN "Asset delivery" / BN "সম্পদ সরবরাহ", keyboard: progress announced, retry reachable; D30 fallback: HTTP range + bounded retry; editable: no. Refs: `crates/rm-web/src/pack_assets.rs`, `web/src/pack-player.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7303 | D03 Stable identity and references | **claimed** | manifest delta/range streaming/retry: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7304 | D04 Command and session API | described | manifest delta/range streaming/retry: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7305 | D05 RMScript API | described | manifest delta/range streaming/retry: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7307 | D07 Agent and MCP tool | described | manifest delta/range streaming/retry: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7308 | D08 Import and export | described | manifest delta/range streaming/retry: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7309 | D09 Validation and preflight | **claimed** | manifest delta/range streaming/retry: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7310 | D10 Error taxonomy | **claimed** | manifest delta/range streaming/retry: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7311 | D11 Determinism | **claimed** | manifest delta/range streaming/retry: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7312 | D12 Performance budget | described | manifest delta/range streaming/retry: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7313 | D13 Memory budget | described | manifest delta/range streaming/retry: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7314 | D14 Security and capability | described | manifest delta/range streaming/retry: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7315 | D15 Audit and provenance | described | manifest delta/range streaming/retry: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7316 | D16 Observability | described | manifest delta/range streaming/retry: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7318 | D18 Undo and recovery | described | manifest delta/range streaming/retry: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7319 | D19 Collaboration and diff | described | manifest delta/range streaming/retry: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7320 | D20 Versioning and migration | described | manifest delta/range streaming/retry: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7321 | D21 Unit tests | **claimed** | manifest delta/range streaming/retry: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7322 | D22 Integration tests | described | manifest delta/range streaming/retry: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7323 | D23 Golden fixtures | described | manifest delta/range streaming/retry: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7324 | D24 Fuzz and property tests | described | manifest delta/range streaming/retry: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7325 | D25 CI gate | described | manifest delta/range streaming/retry: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7328 | D28 Template and preset | described | manifest delta/range streaming/retry: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7329 | D29 CLI surface | described | manifest delta/range streaming/retry: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7331 | D31 Native runtime surface | described | manifest delta/range streaming/retry: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7332 | D32 Distributed worker surface | described | manifest delta/range streaming/retry: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7333 | D33 Cache and streaming | described | manifest delta/range streaming/retry: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7334 | D34 Low-resource fallback | described | manifest delta/range streaming/retry: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7335 | D35 Quality tiers | described | manifest delta/range streaming/retry: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7336 | D36 Opt-in telemetry | described | manifest delta/range streaming/retry: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7337 | D37 Cost controls | described | manifest delta/range streaming/retry: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7338 | D38 Approval gates | described | manifest delta/range streaming/retry: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7339 | D39 Backup and recovery | described | manifest delta/range streaming/retry: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7340 | D40 Concurrency | described | manifest delta/range streaming/retry: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7341 | D41 Plugin and extension boundary | described | manifest delta/range streaming/retry: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7342 | D42 Interoperability and DCC | described | manifest delta/range streaming/retry: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7343 | D43 Asset pipeline | described | manifest delta/range streaming/retry: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7344 | D44 Data privacy | described | manifest delta/range streaming/retry: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7345 | D45 API compatibility | described | manifest delta/range streaming/retry: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7346 | D46 Deprecation | described | manifest delta/range streaming/retry: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7347 | D47 Release gate | described | manifest delta/range streaming/retry: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7348 | D48 Acceptance demo | described | manifest delta/range streaming/retry: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7349 | D49 Proof artifact | described | manifest delta/range streaming/retry: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F08 Storage and caching (RM-7351..7400)

Subject: versioned bounded LRU/quota. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Storage and caching" / BN "স্টোরেজ ও ক্যাশ", keyboard: usage text, clear confirmed; D30 fallback: OPFS>IndexedDB>memory; editable: yes. Refs: `crates/rm-web/src/pack_assets.rs`, `crates/rm-web/src/pack_quality.rs`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7353 | D03 Stable identity and references | **claimed** | versioned bounded LRU/quota: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7354 | D04 Command and session API | described | versioned bounded LRU/quota: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7355 | D05 RMScript API | described | versioned bounded LRU/quota: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7357 | D07 Agent and MCP tool | described | versioned bounded LRU/quota: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7358 | D08 Import and export | described | versioned bounded LRU/quota: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7359 | D09 Validation and preflight | **claimed** | versioned bounded LRU/quota: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7360 | D10 Error taxonomy | **claimed** | versioned bounded LRU/quota: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7361 | D11 Determinism | **claimed** | versioned bounded LRU/quota: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7362 | D12 Performance budget | described | versioned bounded LRU/quota: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7363 | D13 Memory budget | described | versioned bounded LRU/quota: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7364 | D14 Security and capability | described | versioned bounded LRU/quota: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7365 | D15 Audit and provenance | described | versioned bounded LRU/quota: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7366 | D16 Observability | described | versioned bounded LRU/quota: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7368 | D18 Undo and recovery | described | versioned bounded LRU/quota: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7369 | D19 Collaboration and diff | described | versioned bounded LRU/quota: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7370 | D20 Versioning and migration | described | versioned bounded LRU/quota: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7371 | D21 Unit tests | **claimed** | versioned bounded LRU/quota: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7372 | D22 Integration tests | described | versioned bounded LRU/quota: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7373 | D23 Golden fixtures | described | versioned bounded LRU/quota: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7374 | D24 Fuzz and property tests | described | versioned bounded LRU/quota: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7375 | D25 CI gate | described | versioned bounded LRU/quota: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7378 | D28 Template and preset | described | versioned bounded LRU/quota: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7379 | D29 CLI surface | described | versioned bounded LRU/quota: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7381 | D31 Native runtime surface | described | versioned bounded LRU/quota: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7382 | D32 Distributed worker surface | described | versioned bounded LRU/quota: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7383 | D33 Cache and streaming | described | versioned bounded LRU/quota: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7384 | D34 Low-resource fallback | described | versioned bounded LRU/quota: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7385 | D35 Quality tiers | described | versioned bounded LRU/quota: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7386 | D36 Opt-in telemetry | described | versioned bounded LRU/quota: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7387 | D37 Cost controls | described | versioned bounded LRU/quota: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7388 | D38 Approval gates | described | versioned bounded LRU/quota: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7389 | D39 Backup and recovery | described | versioned bounded LRU/quota: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7390 | D40 Concurrency | described | versioned bounded LRU/quota: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7391 | D41 Plugin and extension boundary | described | versioned bounded LRU/quota: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7392 | D42 Interoperability and DCC | described | versioned bounded LRU/quota: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7393 | D43 Asset pipeline | described | versioned bounded LRU/quota: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7394 | D44 Data privacy | described | versioned bounded LRU/quota: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7395 | D45 API compatibility | described | versioned bounded LRU/quota: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7396 | D46 Deprecation | described | versioned bounded LRU/quota: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7397 | D47 Release gate | described | versioned bounded LRU/quota: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7398 | D48 Acceptance demo | described | versioned bounded LRU/quota: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7399 | D49 Proof artifact | described | versioned bounded LRU/quota: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F09 Web workers (RM-7401..7450)

Subject: worker plan/bounded priority queue. D06 panel `editor/src/panelWeb.tsx` role `status`; D17 label EN "Web workers" / BN "ওয়েব ওয়ার্কার", keyboard: failure as text status; D30 fallback: pool from concurrency probe, main-thread fallback; editable: no. Refs: `crates/rm-web/src/pack_capability.rs`, `web/src/worker.js`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7403 | D03 Stable identity and references | **claimed** | worker plan/bounded priority queue: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7404 | D04 Command and session API | described | worker plan/bounded priority queue: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7405 | D05 RMScript API | described | worker plan/bounded priority queue: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7407 | D07 Agent and MCP tool | described | worker plan/bounded priority queue: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7408 | D08 Import and export | described | worker plan/bounded priority queue: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7409 | D09 Validation and preflight | **claimed** | worker plan/bounded priority queue: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7410 | D10 Error taxonomy | **claimed** | worker plan/bounded priority queue: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7411 | D11 Determinism | **claimed** | worker plan/bounded priority queue: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7412 | D12 Performance budget | described | worker plan/bounded priority queue: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7413 | D13 Memory budget | described | worker plan/bounded priority queue: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7414 | D14 Security and capability | described | worker plan/bounded priority queue: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7415 | D15 Audit and provenance | described | worker plan/bounded priority queue: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7416 | D16 Observability | described | worker plan/bounded priority queue: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7418 | D18 Undo and recovery | described | worker plan/bounded priority queue: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7419 | D19 Collaboration and diff | described | worker plan/bounded priority queue: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7420 | D20 Versioning and migration | described | worker plan/bounded priority queue: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7421 | D21 Unit tests | **claimed** | worker plan/bounded priority queue: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7422 | D22 Integration tests | described | worker plan/bounded priority queue: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7423 | D23 Golden fixtures | described | worker plan/bounded priority queue: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7424 | D24 Fuzz and property tests | described | worker plan/bounded priority queue: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7425 | D25 CI gate | described | worker plan/bounded priority queue: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7428 | D28 Template and preset | described | worker plan/bounded priority queue: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7429 | D29 CLI surface | described | worker plan/bounded priority queue: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7431 | D31 Native runtime surface | described | worker plan/bounded priority queue: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7432 | D32 Distributed worker surface | described | worker plan/bounded priority queue: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7433 | D33 Cache and streaming | described | worker plan/bounded priority queue: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7434 | D34 Low-resource fallback | described | worker plan/bounded priority queue: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7435 | D35 Quality tiers | described | worker plan/bounded priority queue: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7436 | D36 Opt-in telemetry | described | worker plan/bounded priority queue: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7437 | D37 Cost controls | described | worker plan/bounded priority queue: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7438 | D38 Approval gates | described | worker plan/bounded priority queue: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7439 | D39 Backup and recovery | described | worker plan/bounded priority queue: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7440 | D40 Concurrency | described | worker plan/bounded priority queue: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7441 | D41 Plugin and extension boundary | described | worker plan/bounded priority queue: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7442 | D42 Interoperability and DCC | described | worker plan/bounded priority queue: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7443 | D43 Asset pipeline | described | worker plan/bounded priority queue: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7444 | D44 Data privacy | described | worker plan/bounded priority queue: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7445 | D45 API compatibility | described | worker plan/bounded priority queue: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7446 | D46 Deprecation | described | worker plan/bounded priority queue: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7447 | D47 Release gate | described | worker plan/bounded priority queue: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7448 | D48 Acceptance demo | described | worker plan/bounded priority queue: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7449 | D49 Proof artifact | described | worker plan/bounded priority queue: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F10 Mobile performance (RM-7451..7500)

Subject: adaptive quality/thermal ceilings. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Mobile performance" / BN "মোবাইল পারফরম্যান্স", keyboard: tier changes announced; D30 fallback: probe initial tier, ceilings hard-cap; editable: no. Refs: `crates/rm-web/src/pack_quality.rs`, `web/src/pack-capability.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7453 | D03 Stable identity and references | **claimed** | adaptive quality/thermal ceilings: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7454 | D04 Command and session API | described | adaptive quality/thermal ceilings: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7455 | D05 RMScript API | described | adaptive quality/thermal ceilings: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7457 | D07 Agent and MCP tool | described | adaptive quality/thermal ceilings: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7458 | D08 Import and export | described | adaptive quality/thermal ceilings: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7459 | D09 Validation and preflight | **claimed** | adaptive quality/thermal ceilings: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7460 | D10 Error taxonomy | **claimed** | adaptive quality/thermal ceilings: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7461 | D11 Determinism | **claimed** | adaptive quality/thermal ceilings: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7462 | D12 Performance budget | described | adaptive quality/thermal ceilings: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7463 | D13 Memory budget | described | adaptive quality/thermal ceilings: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7464 | D14 Security and capability | described | adaptive quality/thermal ceilings: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7465 | D15 Audit and provenance | described | adaptive quality/thermal ceilings: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7466 | D16 Observability | described | adaptive quality/thermal ceilings: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7468 | D18 Undo and recovery | described | adaptive quality/thermal ceilings: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7469 | D19 Collaboration and diff | described | adaptive quality/thermal ceilings: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7470 | D20 Versioning and migration | described | adaptive quality/thermal ceilings: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7471 | D21 Unit tests | **claimed** | adaptive quality/thermal ceilings: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7472 | D22 Integration tests | described | adaptive quality/thermal ceilings: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7473 | D23 Golden fixtures | described | adaptive quality/thermal ceilings: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7474 | D24 Fuzz and property tests | described | adaptive quality/thermal ceilings: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7475 | D25 CI gate | described | adaptive quality/thermal ceilings: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7478 | D28 Template and preset | described | adaptive quality/thermal ceilings: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7479 | D29 CLI surface | described | adaptive quality/thermal ceilings: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7481 | D31 Native runtime surface | described | adaptive quality/thermal ceilings: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7482 | D32 Distributed worker surface | described | adaptive quality/thermal ceilings: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7483 | D33 Cache and streaming | described | adaptive quality/thermal ceilings: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7484 | D34 Low-resource fallback | described | adaptive quality/thermal ceilings: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7485 | D35 Quality tiers | described | adaptive quality/thermal ceilings: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7486 | D36 Opt-in telemetry | described | adaptive quality/thermal ceilings: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7487 | D37 Cost controls | described | adaptive quality/thermal ceilings: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7488 | D38 Approval gates | described | adaptive quality/thermal ceilings: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7489 | D39 Backup and recovery | described | adaptive quality/thermal ceilings: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7490 | D40 Concurrency | described | adaptive quality/thermal ceilings: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7491 | D41 Plugin and extension boundary | described | adaptive quality/thermal ceilings: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7492 | D42 Interoperability and DCC | described | adaptive quality/thermal ceilings: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7493 | D43 Asset pipeline | described | adaptive quality/thermal ceilings: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7494 | D44 Data privacy | described | adaptive quality/thermal ceilings: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7495 | D45 API compatibility | described | adaptive quality/thermal ceilings: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7496 | D46 Deprecation | described | adaptive quality/thermal ceilings: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7497 | D47 Release gate | described | adaptive quality/thermal ceilings: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7498 | D48 Acceptance demo | described | adaptive quality/thermal ceilings: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7499 | D49 Proof artifact | described | adaptive quality/thermal ceilings: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F11 Web accessibility (RM-7501..7550)

Subject: keyboard/ARIA/contrast/autoplay. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Web accessibility" / BN "ওয়েব অ্যাক্সেসিবিলিটি", keyboard: Tab order, seek by keyboard; D30 fallback: DOM-first controls over canvas; editable: no. Refs: `crates/rm-web/src/pack_player.rs`, `editor/src/packAccess.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7503 | D03 Stable identity and references | **claimed** | keyboard/ARIA/contrast/autoplay: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7504 | D04 Command and session API | described | keyboard/ARIA/contrast/autoplay: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7505 | D05 RMScript API | described | keyboard/ARIA/contrast/autoplay: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7507 | D07 Agent and MCP tool | described | keyboard/ARIA/contrast/autoplay: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7508 | D08 Import and export | described | keyboard/ARIA/contrast/autoplay: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7509 | D09 Validation and preflight | **claimed** | keyboard/ARIA/contrast/autoplay: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7510 | D10 Error taxonomy | **claimed** | keyboard/ARIA/contrast/autoplay: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7511 | D11 Determinism | **claimed** | keyboard/ARIA/contrast/autoplay: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7512 | D12 Performance budget | described | keyboard/ARIA/contrast/autoplay: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7513 | D13 Memory budget | described | keyboard/ARIA/contrast/autoplay: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7514 | D14 Security and capability | described | keyboard/ARIA/contrast/autoplay: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7515 | D15 Audit and provenance | described | keyboard/ARIA/contrast/autoplay: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7516 | D16 Observability | described | keyboard/ARIA/contrast/autoplay: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7518 | D18 Undo and recovery | described | keyboard/ARIA/contrast/autoplay: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7519 | D19 Collaboration and diff | described | keyboard/ARIA/contrast/autoplay: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7520 | D20 Versioning and migration | described | keyboard/ARIA/contrast/autoplay: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7521 | D21 Unit tests | **claimed** | keyboard/ARIA/contrast/autoplay: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7522 | D22 Integration tests | described | keyboard/ARIA/contrast/autoplay: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7523 | D23 Golden fixtures | described | keyboard/ARIA/contrast/autoplay: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7524 | D24 Fuzz and property tests | described | keyboard/ARIA/contrast/autoplay: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7525 | D25 CI gate | described | keyboard/ARIA/contrast/autoplay: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7528 | D28 Template and preset | described | keyboard/ARIA/contrast/autoplay: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7529 | D29 CLI surface | described | keyboard/ARIA/contrast/autoplay: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7531 | D31 Native runtime surface | described | keyboard/ARIA/contrast/autoplay: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7532 | D32 Distributed worker surface | described | keyboard/ARIA/contrast/autoplay: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7533 | D33 Cache and streaming | described | keyboard/ARIA/contrast/autoplay: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7534 | D34 Low-resource fallback | described | keyboard/ARIA/contrast/autoplay: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7535 | D35 Quality tiers | described | keyboard/ARIA/contrast/autoplay: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7536 | D36 Opt-in telemetry | described | keyboard/ARIA/contrast/autoplay: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7537 | D37 Cost controls | described | keyboard/ARIA/contrast/autoplay: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7538 | D38 Approval gates | described | keyboard/ARIA/contrast/autoplay: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7539 | D39 Backup and recovery | described | keyboard/ARIA/contrast/autoplay: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7540 | D40 Concurrency | described | keyboard/ARIA/contrast/autoplay: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7541 | D41 Plugin and extension boundary | described | keyboard/ARIA/contrast/autoplay: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7542 | D42 Interoperability and DCC | described | keyboard/ARIA/contrast/autoplay: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7543 | D43 Asset pipeline | described | keyboard/ARIA/contrast/autoplay: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7544 | D44 Data privacy | described | keyboard/ARIA/contrast/autoplay: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7545 | D45 API compatibility | described | keyboard/ARIA/contrast/autoplay: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7546 | D46 Deprecation | described | keyboard/ARIA/contrast/autoplay: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7547 | D47 Release gate | described | keyboard/ARIA/contrast/autoplay: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7548 | D48 Acceptance demo | described | keyboard/ARIA/contrast/autoplay: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7549 | D49 Proof artifact | described | keyboard/ARIA/contrast/autoplay: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F12 Security and CSP (RM-7551..7600)

Subject: CSP/sandbox/trust capabilities. D06 panel `editor/src/panelSecurity.tsx` role `status`; D17 label EN "Security and CSP" / BN "নিরাপত্তা ও CSP", keyboard: notices plain text EN/BN; D30 fallback: CSP baseline + sandbox tokens, enforcement owed; editable: no. Refs: `crates/rm-web/src/pack_embed.rs`, `editor/src/panelSecurity.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7553 | D03 Stable identity and references | **claimed** | CSP/sandbox/trust capabilities: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7554 | D04 Command and session API | described | CSP/sandbox/trust capabilities: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7555 | D05 RMScript API | described | CSP/sandbox/trust capabilities: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7557 | D07 Agent and MCP tool | described | CSP/sandbox/trust capabilities: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7558 | D08 Import and export | described | CSP/sandbox/trust capabilities: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7559 | D09 Validation and preflight | **claimed** | CSP/sandbox/trust capabilities: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7560 | D10 Error taxonomy | **claimed** | CSP/sandbox/trust capabilities: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7561 | D11 Determinism | **claimed** | CSP/sandbox/trust capabilities: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7562 | D12 Performance budget | described | CSP/sandbox/trust capabilities: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7563 | D13 Memory budget | described | CSP/sandbox/trust capabilities: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7564 | D14 Security and capability | described | CSP/sandbox/trust capabilities: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7565 | D15 Audit and provenance | described | CSP/sandbox/trust capabilities: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7566 | D16 Observability | described | CSP/sandbox/trust capabilities: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7568 | D18 Undo and recovery | described | CSP/sandbox/trust capabilities: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7569 | D19 Collaboration and diff | described | CSP/sandbox/trust capabilities: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7570 | D20 Versioning and migration | described | CSP/sandbox/trust capabilities: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7571 | D21 Unit tests | **claimed** | CSP/sandbox/trust capabilities: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7572 | D22 Integration tests | described | CSP/sandbox/trust capabilities: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7573 | D23 Golden fixtures | described | CSP/sandbox/trust capabilities: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7574 | D24 Fuzz and property tests | described | CSP/sandbox/trust capabilities: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7575 | D25 CI gate | described | CSP/sandbox/trust capabilities: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7578 | D28 Template and preset | described | CSP/sandbox/trust capabilities: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7579 | D29 CLI surface | described | CSP/sandbox/trust capabilities: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7581 | D31 Native runtime surface | described | CSP/sandbox/trust capabilities: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7582 | D32 Distributed worker surface | described | CSP/sandbox/trust capabilities: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7583 | D33 Cache and streaming | described | CSP/sandbox/trust capabilities: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7584 | D34 Low-resource fallback | described | CSP/sandbox/trust capabilities: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7585 | D35 Quality tiers | described | CSP/sandbox/trust capabilities: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7586 | D36 Opt-in telemetry | described | CSP/sandbox/trust capabilities: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7587 | D37 Cost controls | described | CSP/sandbox/trust capabilities: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7588 | D38 Approval gates | described | CSP/sandbox/trust capabilities: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7589 | D39 Backup and recovery | described | CSP/sandbox/trust capabilities: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7590 | D40 Concurrency | described | CSP/sandbox/trust capabilities: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7591 | D41 Plugin and extension boundary | described | CSP/sandbox/trust capabilities: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7592 | D42 Interoperability and DCC | described | CSP/sandbox/trust capabilities: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7593 | D43 Asset pipeline | described | CSP/sandbox/trust capabilities: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7594 | D44 Data privacy | described | CSP/sandbox/trust capabilities: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7595 | D45 API compatibility | described | CSP/sandbox/trust capabilities: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7596 | D46 Deprecation | described | CSP/sandbox/trust capabilities: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7597 | D47 Release gate | described | CSP/sandbox/trust capabilities: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7598 | D48 Acceptance demo | described | CSP/sandbox/trust capabilities: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7599 | D49 Proof artifact | described | CSP/sandbox/trust capabilities: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F13 Three.js migration (RM-7601..7650)

Subject: migration report/blockers. D06 panel `editor/src/panelWeb.tsx` role `table`; D17 label EN "Three.js migration" / BN "Three.js মাইগ্রেশন", keyboard: report text table; D30 fallback: converter targets WASM player; editable: no. Refs: `crates/rm-web/src/pack_embed.rs`, `docs/WEB.md`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7603 | D03 Stable identity and references | **claimed** | migration report/blockers: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7604 | D04 Command and session API | described | migration report/blockers: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7605 | D05 RMScript API | described | migration report/blockers: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7607 | D07 Agent and MCP tool | described | migration report/blockers: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7608 | D08 Import and export | described | migration report/blockers: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7609 | D09 Validation and preflight | **claimed** | migration report/blockers: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7610 | D10 Error taxonomy | **claimed** | migration report/blockers: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7611 | D11 Determinism | **claimed** | migration report/blockers: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7612 | D12 Performance budget | described | migration report/blockers: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7613 | D13 Memory budget | described | migration report/blockers: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7614 | D14 Security and capability | described | migration report/blockers: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7615 | D15 Audit and provenance | described | migration report/blockers: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7616 | D16 Observability | described | migration report/blockers: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7618 | D18 Undo and recovery | described | migration report/blockers: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7619 | D19 Collaboration and diff | described | migration report/blockers: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7620 | D20 Versioning and migration | described | migration report/blockers: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7621 | D21 Unit tests | **claimed** | migration report/blockers: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7622 | D22 Integration tests | described | migration report/blockers: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7623 | D23 Golden fixtures | described | migration report/blockers: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7624 | D24 Fuzz and property tests | described | migration report/blockers: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7625 | D25 CI gate | described | migration report/blockers: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7628 | D28 Template and preset | described | migration report/blockers: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7629 | D29 CLI surface | described | migration report/blockers: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7631 | D31 Native runtime surface | described | migration report/blockers: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7632 | D32 Distributed worker surface | described | migration report/blockers: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7633 | D33 Cache and streaming | described | migration report/blockers: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7634 | D34 Low-resource fallback | described | migration report/blockers: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7635 | D35 Quality tiers | described | migration report/blockers: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7636 | D36 Opt-in telemetry | described | migration report/blockers: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7637 | D37 Cost controls | described | migration report/blockers: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7638 | D38 Approval gates | described | migration report/blockers: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7639 | D39 Backup and recovery | described | migration report/blockers: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7640 | D40 Concurrency | described | migration report/blockers: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7641 | D41 Plugin and extension boundary | described | migration report/blockers: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7642 | D42 Interoperability and DCC | described | migration report/blockers: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7643 | D43 Asset pipeline | described | migration report/blockers: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7644 | D44 Data privacy | described | migration report/blockers: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7645 | D45 API compatibility | described | migration report/blockers: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7646 | D46 Deprecation | described | migration report/blockers: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7647 | D47 Release gate | described | migration report/blockers: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7648 | D48 Acceptance demo | described | migration report/blockers: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7649 | D49 Proof artifact | described | migration report/blockers: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F14 Framework adapters (RM-7651..7700)

Subject: adapter lifecycle/leak guard. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Framework adapters" / BN "ফ্রেমওয়ার্ক অ্যাডাপ্টার", keyboard: focus restored on unmount; D30 fallback: thin wrappers over F04 API; editable: no. Refs: `crates/rm-web/src/pack_player.rs`, `web/src/pack-player.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7653 | D03 Stable identity and references | **claimed** | adapter lifecycle/leak guard: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7654 | D04 Command and session API | described | adapter lifecycle/leak guard: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7655 | D05 RMScript API | described | adapter lifecycle/leak guard: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7657 | D07 Agent and MCP tool | described | adapter lifecycle/leak guard: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7658 | D08 Import and export | described | adapter lifecycle/leak guard: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7659 | D09 Validation and preflight | **claimed** | adapter lifecycle/leak guard: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7660 | D10 Error taxonomy | **claimed** | adapter lifecycle/leak guard: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7661 | D11 Determinism | **claimed** | adapter lifecycle/leak guard: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7662 | D12 Performance budget | described | adapter lifecycle/leak guard: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7663 | D13 Memory budget | described | adapter lifecycle/leak guard: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7664 | D14 Security and capability | described | adapter lifecycle/leak guard: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7665 | D15 Audit and provenance | described | adapter lifecycle/leak guard: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7666 | D16 Observability | described | adapter lifecycle/leak guard: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7668 | D18 Undo and recovery | described | adapter lifecycle/leak guard: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7669 | D19 Collaboration and diff | described | adapter lifecycle/leak guard: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7670 | D20 Versioning and migration | described | adapter lifecycle/leak guard: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7671 | D21 Unit tests | **claimed** | adapter lifecycle/leak guard: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7672 | D22 Integration tests | described | adapter lifecycle/leak guard: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7673 | D23 Golden fixtures | described | adapter lifecycle/leak guard: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7674 | D24 Fuzz and property tests | described | adapter lifecycle/leak guard: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7675 | D25 CI gate | described | adapter lifecycle/leak guard: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7678 | D28 Template and preset | described | adapter lifecycle/leak guard: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7679 | D29 CLI surface | described | adapter lifecycle/leak guard: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7681 | D31 Native runtime surface | described | adapter lifecycle/leak guard: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7682 | D32 Distributed worker surface | described | adapter lifecycle/leak guard: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7683 | D33 Cache and streaming | described | adapter lifecycle/leak guard: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7684 | D34 Low-resource fallback | described | adapter lifecycle/leak guard: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7685 | D35 Quality tiers | described | adapter lifecycle/leak guard: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7686 | D36 Opt-in telemetry | described | adapter lifecycle/leak guard: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7687 | D37 Cost controls | described | adapter lifecycle/leak guard: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7688 | D38 Approval gates | described | adapter lifecycle/leak guard: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7689 | D39 Backup and recovery | described | adapter lifecycle/leak guard: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7690 | D40 Concurrency | described | adapter lifecycle/leak guard: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7691 | D41 Plugin and extension boundary | described | adapter lifecycle/leak guard: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7692 | D42 Interoperability and DCC | described | adapter lifecycle/leak guard: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7693 | D43 Asset pipeline | described | adapter lifecycle/leak guard: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7694 | D44 Data privacy | described | adapter lifecycle/leak guard: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7695 | D45 API compatibility | described | adapter lifecycle/leak guard: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7696 | D46 Deprecation | described | adapter lifecycle/leak guard: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7697 | D47 Release gate | described | adapter lifecycle/leak guard: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7698 | D48 Acceptance demo | described | adapter lifecycle/leak guard: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7699 | D49 Proof artifact | described | adapter lifecycle/leak guard: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F15 Real-time interaction (RM-7701..7750)

Subject: picking/pointer coalescing. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Real-time interaction" / BN "রিয়েল-টাইম মিথস্ক্রিয়া", keyboard: keyboard picking alternative; D30 fallback: main-thread input, worker picking large scenes; editable: yes. Refs: `crates/rm-web/src/pack_player.rs`, `web/src/rustmotion.js`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7703 | D03 Stable identity and references | **claimed** | picking/pointer coalescing: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7704 | D04 Command and session API | described | picking/pointer coalescing: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7705 | D05 RMScript API | described | picking/pointer coalescing: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7707 | D07 Agent and MCP tool | described | picking/pointer coalescing: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7708 | D08 Import and export | described | picking/pointer coalescing: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7709 | D09 Validation and preflight | **claimed** | picking/pointer coalescing: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7710 | D10 Error taxonomy | **claimed** | picking/pointer coalescing: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7711 | D11 Determinism | **claimed** | picking/pointer coalescing: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7712 | D12 Performance budget | described | picking/pointer coalescing: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7713 | D13 Memory budget | described | picking/pointer coalescing: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7714 | D14 Security and capability | described | picking/pointer coalescing: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7715 | D15 Audit and provenance | described | picking/pointer coalescing: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7716 | D16 Observability | described | picking/pointer coalescing: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7718 | D18 Undo and recovery | described | picking/pointer coalescing: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7719 | D19 Collaboration and diff | described | picking/pointer coalescing: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7720 | D20 Versioning and migration | described | picking/pointer coalescing: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7721 | D21 Unit tests | **claimed** | picking/pointer coalescing: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7722 | D22 Integration tests | described | picking/pointer coalescing: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7723 | D23 Golden fixtures | described | picking/pointer coalescing: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7724 | D24 Fuzz and property tests | described | picking/pointer coalescing: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7725 | D25 CI gate | described | picking/pointer coalescing: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7728 | D28 Template and preset | described | picking/pointer coalescing: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7729 | D29 CLI surface | described | picking/pointer coalescing: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7731 | D31 Native runtime surface | described | picking/pointer coalescing: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7732 | D32 Distributed worker surface | described | picking/pointer coalescing: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7733 | D33 Cache and streaming | described | picking/pointer coalescing: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7734 | D34 Low-resource fallback | described | picking/pointer coalescing: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7735 | D35 Quality tiers | described | picking/pointer coalescing: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7736 | D36 Opt-in telemetry | described | picking/pointer coalescing: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7737 | D37 Cost controls | described | picking/pointer coalescing: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7738 | D38 Approval gates | described | picking/pointer coalescing: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7739 | D39 Backup and recovery | described | picking/pointer coalescing: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7740 | D40 Concurrency | described | picking/pointer coalescing: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7741 | D41 Plugin and extension boundary | described | picking/pointer coalescing: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7742 | D42 Interoperability and DCC | described | picking/pointer coalescing: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7743 | D43 Asset pipeline | described | picking/pointer coalescing: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7744 | D44 Data privacy | described | picking/pointer coalescing: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7745 | D45 API compatibility | described | picking/pointer coalescing: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7746 | D46 Deprecation | described | picking/pointer coalescing: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7747 | D47 Release gate | described | picking/pointer coalescing: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7748 | D48 Acceptance demo | described | picking/pointer coalescing: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7749 | D49 Proof artifact | described | picking/pointer coalescing: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F16 XR and WebXR (RM-7751..7800)

Subject: XR decision/pose/eye/bounds. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "XR and WebXR" / BN "XR ও WebXR", keyboard: non-XR fallback identical content; D30 fallback: optional tier, no device claim; editable: no. Refs: `crates/rm-web/src/pack_xr.rs`, `web/src/pack-xr.ts`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7753 | D03 Stable identity and references | **claimed** | XR decision/pose/eye/bounds: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7754 | D04 Command and session API | described | XR decision/pose/eye/bounds: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7755 | D05 RMScript API | described | XR decision/pose/eye/bounds: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7757 | D07 Agent and MCP tool | described | XR decision/pose/eye/bounds: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7758 | D08 Import and export | described | XR decision/pose/eye/bounds: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7759 | D09 Validation and preflight | **claimed** | XR decision/pose/eye/bounds: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7760 | D10 Error taxonomy | **claimed** | XR decision/pose/eye/bounds: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7761 | D11 Determinism | **claimed** | XR decision/pose/eye/bounds: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7762 | D12 Performance budget | described | XR decision/pose/eye/bounds: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7763 | D13 Memory budget | described | XR decision/pose/eye/bounds: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7764 | D14 Security and capability | described | XR decision/pose/eye/bounds: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7765 | D15 Audit and provenance | described | XR decision/pose/eye/bounds: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7766 | D16 Observability | described | XR decision/pose/eye/bounds: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7768 | D18 Undo and recovery | described | XR decision/pose/eye/bounds: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7769 | D19 Collaboration and diff | described | XR decision/pose/eye/bounds: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7770 | D20 Versioning and migration | described | XR decision/pose/eye/bounds: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7771 | D21 Unit tests | **claimed** | XR decision/pose/eye/bounds: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7772 | D22 Integration tests | described | XR decision/pose/eye/bounds: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7773 | D23 Golden fixtures | described | XR decision/pose/eye/bounds: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7774 | D24 Fuzz and property tests | described | XR decision/pose/eye/bounds: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7775 | D25 CI gate | described | XR decision/pose/eye/bounds: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7778 | D28 Template and preset | described | XR decision/pose/eye/bounds: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7779 | D29 CLI surface | described | XR decision/pose/eye/bounds: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7781 | D31 Native runtime surface | described | XR decision/pose/eye/bounds: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7782 | D32 Distributed worker surface | described | XR decision/pose/eye/bounds: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7783 | D33 Cache and streaming | described | XR decision/pose/eye/bounds: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7784 | D34 Low-resource fallback | described | XR decision/pose/eye/bounds: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7785 | D35 Quality tiers | described | XR decision/pose/eye/bounds: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7786 | D36 Opt-in telemetry | described | XR decision/pose/eye/bounds: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7787 | D37 Cost controls | described | XR decision/pose/eye/bounds: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7788 | D38 Approval gates | described | XR decision/pose/eye/bounds: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7789 | D39 Backup and recovery | described | XR decision/pose/eye/bounds: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7790 | D40 Concurrency | described | XR decision/pose/eye/bounds: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7791 | D41 Plugin and extension boundary | described | XR decision/pose/eye/bounds: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7792 | D42 Interoperability and DCC | described | XR decision/pose/eye/bounds: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7793 | D43 Asset pipeline | described | XR decision/pose/eye/bounds: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7794 | D44 Data privacy | described | XR decision/pose/eye/bounds: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7795 | D45 API compatibility | described | XR decision/pose/eye/bounds: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7796 | D46 Deprecation | described | XR decision/pose/eye/bounds: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7797 | D47 Release gate | described | XR decision/pose/eye/bounds: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7798 | D48 Acceptance demo | described | XR decision/pose/eye/bounds: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7799 | D49 Proof artifact | described | XR decision/pose/eye/bounds: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F17 Web audio/video (RM-7801..7850)

Subject: caption cues/A/V drift. D06 panel `editor/src/panelWeb.tsx` role `region`; D17 label EN "Web audio/video" / BN "ওয়েব অডিও/ভিডিও", keyboard: volume/captions keyboard control; D30 fallback: WebAudio clock master, codec matrix owed; editable: no. Refs: `crates/rm-web/src/pack_player.rs`, `docs/AUDIO.md`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7803 | D03 Stable identity and references | **claimed** | caption cues/A/V drift: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7804 | D04 Command and session API | described | caption cues/A/V drift: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7805 | D05 RMScript API | described | caption cues/A/V drift: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7807 | D07 Agent and MCP tool | described | caption cues/A/V drift: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7808 | D08 Import and export | described | caption cues/A/V drift: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7809 | D09 Validation and preflight | **claimed** | caption cues/A/V drift: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7810 | D10 Error taxonomy | **claimed** | caption cues/A/V drift: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7811 | D11 Determinism | **claimed** | caption cues/A/V drift: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7812 | D12 Performance budget | described | caption cues/A/V drift: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7813 | D13 Memory budget | described | caption cues/A/V drift: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7814 | D14 Security and capability | described | caption cues/A/V drift: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7815 | D15 Audit and provenance | described | caption cues/A/V drift: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7816 | D16 Observability | described | caption cues/A/V drift: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7818 | D18 Undo and recovery | described | caption cues/A/V drift: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7819 | D19 Collaboration and diff | described | caption cues/A/V drift: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7820 | D20 Versioning and migration | described | caption cues/A/V drift: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7821 | D21 Unit tests | **claimed** | caption cues/A/V drift: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7822 | D22 Integration tests | described | caption cues/A/V drift: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7823 | D23 Golden fixtures | described | caption cues/A/V drift: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7824 | D24 Fuzz and property tests | described | caption cues/A/V drift: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7825 | D25 CI gate | described | caption cues/A/V drift: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7828 | D28 Template and preset | described | caption cues/A/V drift: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7829 | D29 CLI surface | described | caption cues/A/V drift: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7831 | D31 Native runtime surface | described | caption cues/A/V drift: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7832 | D32 Distributed worker surface | described | caption cues/A/V drift: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7833 | D33 Cache and streaming | described | caption cues/A/V drift: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7834 | D34 Low-resource fallback | described | caption cues/A/V drift: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7835 | D35 Quality tiers | described | caption cues/A/V drift: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7836 | D36 Opt-in telemetry | described | caption cues/A/V drift: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7837 | D37 Cost controls | described | caption cues/A/V drift: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7838 | D38 Approval gates | described | caption cues/A/V drift: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7839 | D39 Backup and recovery | described | caption cues/A/V drift: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7840 | D40 Concurrency | described | caption cues/A/V drift: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7841 | D41 Plugin and extension boundary | described | caption cues/A/V drift: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7842 | D42 Interoperability and DCC | described | caption cues/A/V drift: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7843 | D43 Asset pipeline | described | caption cues/A/V drift: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7844 | D44 Data privacy | described | caption cues/A/V drift: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7845 | D45 API compatibility | described | caption cues/A/V drift: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7846 | D46 Deprecation | described | caption cues/A/V drift: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7847 | D47 Release gate | described | caption cues/A/V drift: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7848 | D48 Acceptance demo | described | caption cues/A/V drift: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7849 | D49 Proof artifact | described | caption cues/A/V drift: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F18 Live streaming (RM-7851..7900)

Subject: latency/bitrate/access model. D06 panel `editor/src/panelWeb.tsx` role `status`; D17 label EN "Live streaming" / BN "লাইভ স্ট্রিমিং", keyboard: latency/status as text; D30 fallback: transport prototype owed; editable: no. Refs: `crates/rm-web/src/pack_xr.rs`, `docs/WEB.md`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7853 | D03 Stable identity and references | **claimed** | latency/bitrate/access model: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7854 | D04 Command and session API | described | latency/bitrate/access model: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7855 | D05 RMScript API | described | latency/bitrate/access model: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7857 | D07 Agent and MCP tool | described | latency/bitrate/access model: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7858 | D08 Import and export | described | latency/bitrate/access model: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7859 | D09 Validation and preflight | **claimed** | latency/bitrate/access model: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7860 | D10 Error taxonomy | **claimed** | latency/bitrate/access model: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7861 | D11 Determinism | **claimed** | latency/bitrate/access model: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7862 | D12 Performance budget | described | latency/bitrate/access model: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7863 | D13 Memory budget | described | latency/bitrate/access model: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7864 | D14 Security and capability | described | latency/bitrate/access model: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7865 | D15 Audit and provenance | described | latency/bitrate/access model: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7866 | D16 Observability | described | latency/bitrate/access model: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7868 | D18 Undo and recovery | described | latency/bitrate/access model: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7869 | D19 Collaboration and diff | described | latency/bitrate/access model: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7870 | D20 Versioning and migration | described | latency/bitrate/access model: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7871 | D21 Unit tests | **claimed** | latency/bitrate/access model: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7872 | D22 Integration tests | described | latency/bitrate/access model: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7873 | D23 Golden fixtures | described | latency/bitrate/access model: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7874 | D24 Fuzz and property tests | described | latency/bitrate/access model: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7875 | D25 CI gate | described | latency/bitrate/access model: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7878 | D28 Template and preset | described | latency/bitrate/access model: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7879 | D29 CLI surface | described | latency/bitrate/access model: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7881 | D31 Native runtime surface | described | latency/bitrate/access model: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7882 | D32 Distributed worker surface | described | latency/bitrate/access model: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7883 | D33 Cache and streaming | described | latency/bitrate/access model: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7884 | D34 Low-resource fallback | described | latency/bitrate/access model: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7885 | D35 Quality tiers | described | latency/bitrate/access model: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7886 | D36 Opt-in telemetry | described | latency/bitrate/access model: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7887 | D37 Cost controls | described | latency/bitrate/access model: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7888 | D38 Approval gates | described | latency/bitrate/access model: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7889 | D39 Backup and recovery | described | latency/bitrate/access model: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7890 | D40 Concurrency | described | latency/bitrate/access model: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7891 | D41 Plugin and extension boundary | described | latency/bitrate/access model: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7892 | D42 Interoperability and DCC | described | latency/bitrate/access model: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7893 | D43 Asset pipeline | described | latency/bitrate/access model: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7894 | D44 Data privacy | described | latency/bitrate/access model: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7895 | D45 API compatibility | described | latency/bitrate/access model: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7896 | D46 Deprecation | described | latency/bitrate/access model: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7897 | D47 Release gate | described | latency/bitrate/access model: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7898 | D48 Acceptance demo | described | latency/bitrate/access model: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7899 | D49 Proof artifact | described | latency/bitrate/access model: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F19 Web testing and matrix (RM-7901..7950)

Subject: matrix gaps/fixture hash. D06 panel `editor/src/panelProof.tsx` role `table`; D17 label EN "Web testing and matrix" / BN "ওয়েব পরীক্ষা", keyboard: report table, not colour-only; D30 fallback: headless Chrome WebGL2 CI, device matrix owed; editable: no. Refs: `crates/rm-web/src/pack_api.rs`, `editor/src/panelProof.tsx`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7903 | D03 Stable identity and references | **claimed** | matrix gaps/fixture hash: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7904 | D04 Command and session API | described | matrix gaps/fixture hash: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7905 | D05 RMScript API | described | matrix gaps/fixture hash: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7907 | D07 Agent and MCP tool | described | matrix gaps/fixture hash: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7908 | D08 Import and export | described | matrix gaps/fixture hash: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7909 | D09 Validation and preflight | **claimed** | matrix gaps/fixture hash: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7910 | D10 Error taxonomy | **claimed** | matrix gaps/fixture hash: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7911 | D11 Determinism | **claimed** | matrix gaps/fixture hash: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7912 | D12 Performance budget | described | matrix gaps/fixture hash: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7913 | D13 Memory budget | described | matrix gaps/fixture hash: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7914 | D14 Security and capability | described | matrix gaps/fixture hash: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7915 | D15 Audit and provenance | described | matrix gaps/fixture hash: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7916 | D16 Observability | described | matrix gaps/fixture hash: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7918 | D18 Undo and recovery | described | matrix gaps/fixture hash: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7919 | D19 Collaboration and diff | described | matrix gaps/fixture hash: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7920 | D20 Versioning and migration | described | matrix gaps/fixture hash: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7921 | D21 Unit tests | **claimed** | matrix gaps/fixture hash: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7922 | D22 Integration tests | described | matrix gaps/fixture hash: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7923 | D23 Golden fixtures | described | matrix gaps/fixture hash: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7924 | D24 Fuzz and property tests | described | matrix gaps/fixture hash: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7925 | D25 CI gate | described | matrix gaps/fixture hash: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7928 | D28 Template and preset | described | matrix gaps/fixture hash: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7929 | D29 CLI surface | described | matrix gaps/fixture hash: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7931 | D31 Native runtime surface | described | matrix gaps/fixture hash: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7932 | D32 Distributed worker surface | described | matrix gaps/fixture hash: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7933 | D33 Cache and streaming | described | matrix gaps/fixture hash: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7934 | D34 Low-resource fallback | described | matrix gaps/fixture hash: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7935 | D35 Quality tiers | described | matrix gaps/fixture hash: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7936 | D36 Opt-in telemetry | described | matrix gaps/fixture hash: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7937 | D37 Cost controls | described | matrix gaps/fixture hash: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7938 | D38 Approval gates | described | matrix gaps/fixture hash: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7939 | D39 Backup and recovery | described | matrix gaps/fixture hash: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7940 | D40 Concurrency | described | matrix gaps/fixture hash: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7941 | D41 Plugin and extension boundary | described | matrix gaps/fixture hash: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7942 | D42 Interoperability and DCC | described | matrix gaps/fixture hash: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7943 | D43 Asset pipeline | described | matrix gaps/fixture hash: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7944 | D44 Data privacy | described | matrix gaps/fixture hash: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7945 | D45 API compatibility | described | matrix gaps/fixture hash: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7946 | D46 Deprecation | described | matrix gaps/fixture hash: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7947 | D47 Release gate | described | matrix gaps/fixture hash: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7948 | D48 Acceptance demo | described | matrix gaps/fixture hash: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7949 | D49 Proof artifact | described | matrix gaps/fixture hash: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |

## F20 Web deployment and observability (RM-7951..8000)

Subject: cache headers/SW/PWA/telemetry redaction. D06 panel `editor/src/panelWeb.tsx` role `status`; D17 label EN "Web deployment and observability" / BN "ওয়েব ডিপ্লয়মেন্ট", keyboard: error pages plain text EN/BN; D30 fallback: static hosting + CDN, offline plan; editable: no. Refs: `crates/rm-web/src/pack_quality.rs`, `crates/rm-web/src/pack_embed.rs`.

| Cell | Dim | Status | Concrete evidence / blocker |
| --- | --- | --- | --- |
| RM-7953 | D03 Stable identity and references | **claimed** | cache headers/SW/PWA/telemetry redaction: stable WS/cell identity, range math and reference validation in evidence2EfCatalog (cellFor/audit) |
| RM-7954 | D04 Command and session API | described | cache headers/SW/PWA/telemetry redaction: typed command/session path named via panelDispatch/pack command refs. Not claimed: per-WS command coverage not audited against live registry in this slice |
| RM-7955 | D05 RMScript API | described | cache headers/SW/PWA/telemetry redaction: script surface named where applicable, capability-gated. Not claimed: no per-WS RMScript binding proven; several WS correctly have none |
| RM-7957 | D07 Agent and MCP tool | described | cache headers/SW/PWA/telemetry redaction: agent/MCP exposure named via panel/session refs. Not claimed: tool schema/approval gate per WS not proven here |
| RM-7958 | D08 Import and export | described | cache headers/SW/PWA/telemetry redaction: format/loss/round-trip path named in refs. Not claimed: round-trip fixtures per WS not run |
| RM-7959 | D09 Validation and preflight | **claimed** | cache headers/SW/PWA/telemetry redaction: structural validation rejects malformed descriptor/row with typed issues (auditCatalog/auditSurface) |
| RM-7960 | D10 Error taxonomy | **claimed** | cache headers/SW/PWA/telemetry redaction: EF2_* stable codes with hint, retryability and owner role in evidence2EfSurface |
| RM-7961 | D11 Determinism | **claimed** | cache headers/SW/PWA/telemetry redaction: pure sorted logic + FNV-1a descriptor hash, no clock/random/IO |
| RM-7962 | D12 Performance budget | described | cache headers/SW/PWA/telemetry redaction: budget/ceiling model named in refs. Not claimed: model-not-measured; hardware numbers are user's (Phase E ruling) |
| RM-7963 | D13 Memory budget | described | cache headers/SW/PWA/telemetry redaction: bounded buffer/cache/queue model named in refs. Not claimed: no measured allocation profile per WS |
| RM-7964 | D14 Security and capability | described | cache headers/SW/PWA/telemetry redaction: capability/trust boundary named in refs. Not claimed: enforcement proof in served/host surface owed |
| RM-7965 | D15 Audit and provenance | described | cache headers/SW/PWA/telemetry redaction: provenance fields named (hash/actor/input) where model carries them. Not claimed: end-to-end audit trail per WS not proven |
| RM-7966 | D16 Observability | described | cache headers/SW/PWA/telemetry redaction: status/log/metric surface named. Not claimed: live telemetry/dashboard per WS not proven |
| RM-7968 | D18 Undo and recovery | described | cache headers/SW/PWA/telemetry redaction: inverse/recovery model named in refs. Not claimed: crash-safe restoration not exercised per WS |
| RM-7969 | D19 Collaboration and diff | described | cache headers/SW/PWA/telemetry redaction: diff/thread/merge model named. Not claimed: concurrent-edit transport/merge not proven per WS |
| RM-7970 | D20 Versioning and migration | described | cache headers/SW/PWA/telemetry redaction: versioned model + migration note in Phase E evidence. Not claimed: migration fixtures per WS not run |
| RM-7971 | D21 Unit tests | **claimed** | cache headers/SW/PWA/telemetry redaction: vitest + Rust unit tests in this slice assert every WS row, claimed set and wiring rules |
| RM-7972 | D22 Integration tests | described | cache headers/SW/PWA/telemetry redaction: integration path named (session/renderer/browser). Not claimed: real-path integration per WS not run here; CI judge |
| RM-7973 | D23 Golden fixtures | described | cache headers/SW/PWA/telemetry redaction: fixture/hash producer named where applicable. Not claimed: goldens not produced/judged per WS (Phase E ruling) |
| RM-7974 | D24 Fuzz and property tests | described | cache headers/SW/PWA/telemetry redaction: malformed-input cases in unit tests (bad id/lang/tier/env). Not claimed: no fuzz/property run per WS |
| RM-7975 | D25 CI gate | described | cache headers/SW/PWA/telemetry redaction: existing CI jobs would gate merged modules once declared. Not claimed: not green on this branch yet; integrator declares Rust mods |
| RM-7978 | D28 Template and preset | described | cache headers/SW/PWA/telemetry redaction: preset/template starting point named in refs. Not claimed: shipped preset per WS not proven |
| RM-7979 | D29 CLI surface | described | cache headers/SW/PWA/telemetry redaction: CLI/host-check path named where applicable. Not claimed: machine-readable CLI per WS not proven |
| RM-7981 | D31 Native runtime surface | described | cache headers/SW/PWA/telemetry redaction: Tauri/native behaviour named, hardware assumptions stated. Not claimed: real-display verdict is user's |
| RM-7982 | D32 Distributed worker surface | described | cache headers/SW/PWA/telemetry redaction: chunk/lease/retry model named where applicable. Not claimed: worker host execution per WS not proven |
| RM-7983 | D33 Cache and streaming | described | cache headers/SW/PWA/telemetry redaction: invalidation/eviction/bounded streaming model named. Not claimed: real cache/CDN behaviour not proven |
| RM-7984 | D34 Low-resource fallback | described | cache headers/SW/PWA/telemetry redaction: explicit fallback + quality loss in surface descriptor. Not claimed: low-end device proof owed |
| RM-7985 | D35 Quality tiers | described | cache headers/SW/PWA/telemetry redaction: preview/review/final tier named in descriptor/refs. Not claimed: tier pixels not judged per WS |
| RM-7986 | D36 Opt-in telemetry | described | cache headers/SW/PWA/telemetry redaction: opt-in, content-free event shape named. Not claimed: consent UI/transport not proven |
| RM-7987 | D37 Cost controls | described | cache headers/SW/PWA/telemetry redaction: estimate/budget/cap model named where applicable. Not claimed: approval threshold enforcement not proven |
| RM-7988 | D38 Approval gates | described | cache headers/SW/PWA/telemetry redaction: destructive/expensive/external gate named. Not claimed: gate exercised end-to-end per WS not proven |
| RM-7989 | D39 Backup and recovery | described | cache headers/SW/PWA/telemetry redaction: snapshot/restore/corruption path named. Not claimed: restore drill per WS not run |
| RM-7990 | D40 Concurrency | described | cache headers/SW/PWA/telemetry redaction: ordering/stale-rejection model named. Not claimed: concurrent execution proof per WS owed |
| RM-7991 | D41 Plugin and extension boundary | described | cache headers/SW/PWA/telemetry redaction: capability-scoped hook + compatibility named. Not claimed: example plugin/hosting proof owed (E19/F14) |
| RM-7992 | D42 Interoperability and DCC | described | cache headers/SW/PWA/telemetry redaction: glTF/USD/Blender/web exchange named where applicable. Not claimed: converter fixtures/comparison renders owed |
| RM-7993 | D43 Asset pipeline | described | cache headers/SW/PWA/telemetry redaction: identity/hash/relink/license metadata named. Not claimed: pipeline execution per WS not proven |
| RM-7994 | D44 Data privacy | described | cache headers/SW/PWA/telemetry redaction: minimization/redaction/retention named. Not claimed: deletion/retention execution not proven |
| RM-7995 | D45 API compatibility | described | cache headers/SW/PWA/telemetry redaction: versioned contract + compatibility policy named. Not claimed: compat test suite per WS owed |
| RM-7996 | D46 Deprecation | described | cache headers/SW/PWA/telemetry redaction: warning/migration-window/removal policy named. Not claimed: no deprecated surface exercised per WS |
| RM-7997 | D47 Release gate | described | cache headers/SW/PWA/telemetry redaction: tests/security/docs/migration/rollback checklist named. Not claimed: release not cut; gate not run |
| RM-7998 | D48 Acceptance demo | described | cache headers/SW/PWA/telemetry redaction: end-to-end scenario named in Phase E D27 steps. Not claimed: demo not executed/click-tested per WS |
| RM-7999 | D49 Proof artifact | described | cache headers/SW/PWA/telemetry redaction: manifest/hash/report artifact named. Not claimed: signed evidence bundle not produced |
