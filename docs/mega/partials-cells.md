# Partials closer — Waves 1-20 + Plan 1 leftovers (Phase A write-all)

Branch `mega/partials` off `mega-write-all`. New files only;
nothing wired into `lib.rs` / editor entry yet (Phase B fix
phase wires + CI-proves). No item is claimed closed here:
"model" = pure logic + unit tests in-file, pending wiring/CI;
"blocked" = real device/external/encoder/signing proof owed.
Avoids duplicating `docs/mega/*-cells.md` pack claims
(Plan 2 WS16-20 / Plan 3 domains); this slice targets only the
named partials in `PROGRAM_STATUS.md` Waves 1-20.

## Files

| File | Covers |
| --- | --- |
| `crates/rm-core/src/partial_render.rs` | render/material/HDR/golden/texture-embed models |
| `crates/rm-core/src/partial_world.rs` | format/world/anim/rig/character models |
| `crates/rm-core/src/partial_finish.rs` | loudness/caption/preflight/distributed-finish models |
| `crates/rm-session/src/partial_session.rs` | transport/session/script-language models |
| `editor/src/partialEditor.ts` + `.test.ts` | gizmo/graph/store/editor-workflow models |

## Partial -> evidence (model) or honest blocked

### Waves 1-6 / Plan 1 leftovers
- RM-0038 BS.1770 loudness: model `gated_loudness_lufs`,
  `k_weight_gain_db`, `true_peak_dbtp` (partial_finish).
  Blocked: cross-check vs FFmpeg on real mixes in CI.
- RM-0039/0040/0551/1551 live store transport: protocol model
  both sides (`TransportSession`, editor `transportSend/Ack/
  Resend`, loopback guard). Blocked: wiring editor handlers to
  rm-session HTTP/stdio + live proof.
- RM-0043 schema deprecation: `schema_field_status`. Model.
- RM-0045 stale-session cleanup: `stale_sessions`. Model;
  reaper wiring blocked on session runtime integration.
- RM-0048/RM-1582 approval gates: `approval_gate`,
  `gated_actions` (incl. save-as/render overwrite),
  editor `approvalNeeded`. Model; UI confirm dialogs blocked.
- RM-0107 unknown-field preservation: `split_fields/merge_fields`.
- RM-0111/RM-0576 stable codes: already closed Wave 6; not re-claimed.
- RM-0124 nested sequences: `flatten_sequence` (cycle/depth-safe).
- RM-0138 provenance: `Provenance::validate/digest`. Model;
  emitting it from render manifests is Phase B wiring.
- RM-0202 normal maps: `tangent_frame/apply_normal_map` CPU ref.
- RM-0211 premultiplied alpha: `Rgba::premultiply/over`.
- RM-0214 cascades: closed Wave 10; point/spot shadows blocked
  (GPU pass work, Vega 7 verdict).
- RM-0221 white-point, RM-0222 temp/tint + Kelvin: model.
- RM-0227 lens effects: distortion/chromatic/flare-ghost model.
- RM-0230 effect stack order: `transmission_pass_order` extends
  fixed order; user-reorderable stack still blocked (graph exec).
- RM-0249/RM-1191/RM-1540/RM-1636/RM-1688/RM-1736 golden sets:
  `frame_stats/golden_compare/ahash/hamming`, `av_fixture_compare`,
  editor `screenshotGoldenDiff`. Blocked: committing golden
  renders/fixtures from CI artifacts (never push frames to git;
  stats/hashes only) + Phase B capture.
- RM-0416 loudnorm labeled op: `loudnorm_plan` (gain+ceiling).
- RM-0555/0556 selection: `selection_consistent`. Model.
- RM-0561/1557 asset browser: editor `assetFilter/assetThumbState`
  (tags/favorites/thumb state). Blocked: real thumbnail renders.
- RM-0562/1572 import staging + drag/drop kinds: `dropKind`.
  Blocked: Tauri OS drag/drop on real display.
- RM-0563 OS drag/drop: blocked (real device/Tauri).
- RM-0564/1305 timeline tangent drag: `tangent_drag` model +
  editor gizmo state machine. Blocked: panel pointer wiring.
- RM-0568/1589 templates: `template_starters` incl. 3d/rigging/
  social. Blocked: starter project contents.
- RM-0571/1567 recovery side-by-side: `recoveryDiff`. Model.
- RM-0572/0575/1577 a11y/RTL: `keyboardNavOrder` model.
  Blocked: full keyboard-nav + RTL proof on real display.
- RM-0594 test IDs: not addressed (editor markup, Phase B).
- RM-0619 preview cache digest: `preview_cache_key` w/ digest.
- RM-0624 playhead/audio waveform sync: not addressed (needs
  waveform data path); honestly remaining.
- RM-0653 worker capacity/health: `worker_score/pick_worker`.
- RM-0659 per-chunk dimension check: `chunk_dimension_check`.
- RM-0687 queue editor/MCP tools: `queue_surface_tools` model;
  registry wiring Phase B.
- RM-0759 property tests curves/hashing: `property_check`,
  `curve_property`. Model; CI run blocked until wired.
- RM-0760 fuzz: `fuzz_targets/mutate` incl. serialization +
  capability boundaries. Blocked: cargo-fuzz targets/CI runs.
- RM-0799 scorecard: `Scorecard` ratio/trend/regression.
- RM-0817 signed artifacts: `SignatureClaim` model only.
  Blocked: real signing keys + first tagged release; not faked.
- RM-0901/0902/0905/0913/0944 collab anchors/annotations/
  artifact-bound approvals/timeline diff: not addressed here
  (pipeline pack owns collab cells); remaining.
- RM-0951/0953/1580 plugin adapters/panels: editor
  `pluginPanelMessage` refuses code exec in declarative panels.
  Blocked: sandboxed plugin code execution.

### Waves 7-8 RMScript
- RM-1053 parser recovery: `parser_recovery_points/recover_after_error`.
- RM-1057/1058 literals + unit types: `UnitValue`, `parse_unit_literal`
  (frames/seconds/degrees/radians/metres, checked arithmetic).
- RM-1061 matrices `mat4_mul`; RM-1062 quat + space tag;
  RM-1063 color-space-tagged `TaggedColor` conversion;
  RM-1064 component validation; RM-1065 sets `set_ops`;
  RM-1068 typed params; RM-1078 mutability rule.
- RM-1087 locale formatting (bn digits, de decimal);
  RM-1088 `group_by`; RM-1089 JSON schema check;
  RM-1092 parent/world transform; RM-1093 state machines.
- RM-1105 heap accounting (alloc-free); RM-1113 watch views;
  RM-1115 profiler buckets incl. renderer calls; RM-1117 REPL
  host binding (session vs null host); RM-1121 doc extraction;
  RM-1124 diagnostics w/ related+fix; RM-1125 formatter comment
  preservation check; RM-1128 scene-fixture harness model;
  RM-1131 fuzz targets; RM-1142 error traces w/ entity/frame/
  command; RM-1144 source-map lookup; RM-1150 cookbook index
  incl. rigging. All model; interpreter/VM/editor wiring Phase B.

### Waves 9-15 world/render/material/anim/rig/character/sim
- RM-1151 shots first-class: `Shot/shot_at/shot_overlaps`.
- RM-1162 scene-ref compositing: `scene_ref_plan` (no flatten).
  Blocked: renderer consuming the plan.
- RM-1165 deformation bounds: `deformed_bounds`.
- RM-1170 skin/morph CPU reference: `skin_lbs/morph_blend`.
- RM-1171 camera rail: Catmull-Rom `rail_sample`.
- RM-1172 text layout model; RM-1173 billboard corners;
  RM-1174 spatial audio gain/pan; RM-1176 seeded particle
  render list; RM-1177 joint validation/clamp; RM-1178 IBL
  mip/roughness plan; RM-1179 heightfield bilinear + foot
  contact; RM-1180 streaming hysteresis; RM-1181 inheritance;
  RM-1182 overlay/effect nodes: pass order only, render blocked.
- RM-1187 material/rig node filters; RM-1188 bones/memory stats;
  RM-1189 debug bones/colliders list; RM-1193 query counters.
- RM-1203/1204/1231/1232/1656/1659 web tiers: blocked
  (browser WebGPU/OffscreenCanvas proof; web pack owns cells).
- RM-1207 storage/staging pools: `pool_bucket/pool_reuse_plan`.
- RM-1209/1217 stencil: `stencil_test/stencil_apply` model.
  Blocked: GPU attachment wiring.
- RM-1211/1212 bind-group + uniform packing validation.
- RM-1222 occlusion gate; RM-1225 DOF CoC + motion-blur
  sample kernels; RM-1237 animated morph weights via
  `morph_blend` weights (renderer wiring blocked);
  RM-1243 shader diagnostics w/ pass+line; RM-1244 hot reload.
- RM-1262 anisotropic GGX `anisotropic_ggx_d` + axes.
- RM-1263 scene-color transmission `transmission_sample`
  (refraction offset, mip by roughness, Beer attenuation,
  Fresnel) + copy pass order. Blocked: GPU scene-color pass.
- RM-1268/1269/1560 material graph: topo sort, type model,
  WGSL generation incl. texture/Fresnel (`graph_wgsl`) +
  editor graph editor model (edge/cycle/layout). Blocked:
  injecting WGSL into scene shader + graph UI rendering.
- RM-1270+ (truncated in ledger): shader type-check model only;
  full naga validation blocked on renderer integration.
- RM-1304 browser playback: blocked (browser proof).
- RM-1315 loop points/named anchors: `loop_region`.
- RM-1320 track kinds incl. camera/effects/script-cue.
- RM-1364 full-body IK residual (honest: not global optimizer);
  RM-1369 auto-rig confidence; RM-1376 spring/cloth coupling;
  RM-1378 ragdoll capsule generation. Physics sim itself Wave 15.
- RM-1405 foot correction; RM-1408 nearest anchor solver;
  RM-1418 mesh LOD pick; RM-1419 key quantization + error.
- RM-1458 cross-machine determinism: `quantized_hash` —
  blocked: second-machine fixture proof.

### Waves 16-20 editor/assets/web/finishing
- RM-1512..1517 debug modes `DEBUG_MODES/debugModePass`;
  RM-1522 quad layout; RM-1541 dense-scene budget checks.
  Blocked: streamed preview re-rendering in those modes.
- Gizmo pointer-drag: editor state machine + hit test.
  Blocked: overlay pointer-event wiring + real display.
- RM-1552 registry-generated buttons: `registry_button_coverage`.
- RM-1554 live shortcut handler from rebind map + conflicts.
- RM-1556 schema inspector; RM-1562 completion/goto;
  RM-1563 REPL history; RM-1568 search ranking incl.
  parameter/script; RM-1570 batch apply preview;
  RM-1573 clipboard ops; RM-1574 prefab override diff;
  RM-1575 re-dock model; RM-1584 diff merge resolution
  (both sides); RM-1587 progress kinds/labels incl.
  import/thumbnail; RM-1588 health sources incl. script
  diagnostics. All model; panel wiring Phase B.
- RM-1589 templates: see RM-0568.
- RM-1605 FBX: `fbx_guidance` (converter path, still no provider).
- RM-1606 USDZ: `package_kind_supported("usdz")` model;
  binary crate writing blocked. RM-1624 package kinds model.
- RM-1610 proxy encode plan; RM-1615 contact-sheet layout;
  RM-1616 KTX2 Basis/ASTC: blocked (encoder); RM-1621/1622
  DCC bridge plan (Blender absent on runner = blocked);
  RM-1625/1626 generated variants; RM-1632 https + resume
  range plan (http refused); RM-1638 large-scene perf:
  `denseSceneBudget` model, CI fixture blocked;
  RM-1641 derivative-cache migration; RM-1644 product scene
  via USDA: not addressed; RM-1647 engine-rendered preview
  source model; RM-1649 release compat matrix lines.
- Texture embedding (grey fox/crate): `texture_embed_plan`
  embeds bytes+mime or names the missing reason; `mip_chain`,
  `variant_pick`, `proxy_ratio`. Blocked: glTF exporter wiring.
- RM-1655/1677-1679 TS decls + framework wrappers: blocked
  (compile-check in CI, web pack owns).
- RM-1660/1662/1667/1675/1676/1683/1685/1689/1695-1699 web:
  blocked/external (device matrix, auth, telemetry, source
  maps); web pack owns cells, not duplicated here.
- RM-1709 HDR: PQ/HLG encode/decode + `hdr_verdict`
  distinguishing metadata-only vs scene-HDR-ready.
  Blocked: HDR scene luminance render + device proof.
- RM-1723 distributed finishing: `distributed_finish_plan`
  chunk submission model. Blocked: batch -> worker queue wiring.
- RM-1730 atomic encode recovery (disk-full/crash/partial);
  RM-1731 cancel honored in render+encode phases;
  RM-1744 remote finishing request guard (https+auth);
  RM-1745 preflight rig/material lists now modeled non-empty
  (`rig_preflight/material_preflight`) + caption safe-area/QA
  (`caption_safe_area/caption_qa/caption_fits`, editor guide).

## Honest remaining / blocked summary
Real-GPU Vega 7, real-display Tauri, browser WebGPU/device
matrix, encoder execution (proxy/KTX2/HDR luminance), signing
keys + tagged release, Blender/DCC on runner, golden fixture
capture from CI, and all Phase B wiring (lib.rs mods, session
registry, editor panels, renderer passes) remain owed.
Nothing here inflates the 570/10,000 ledger.
