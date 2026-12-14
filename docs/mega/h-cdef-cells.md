# Phase H writer 3 — C+D+E+F remaining enforcement cells

Branch `mega/h-cdef` off main `84f89c2` (Phase G ledger,
2,917/10,000). Companion to `h-cdef-evidence.md`. New
files only; no local builds/tests (CI is judge).
**0 cells closed by this branch alone** — modules are not
wired into `lib.rs`/the panel, tests have not run.

## Claim rule

Claimed below = code-exists evidence for integrator
adjudication after (1) wiring: `pub mod proof_cdef_enforce;`
(rm-web), `pub mod proof_cdef_cd;` (rm-render), routing
panel/host surface resolution through `SurfaceGate`, and
(2) green CI on the exact commit. Honest range
**0..=292**: if the gate is merged but never mounted in
the live surface path, the Phase G objection stands and
the integrator should count 0, exactly as Phase G zeroed
the generic models. Ceiling 292 = E+F 200 + C+D 92.

Prior counted, never re-claimed: E+F D01/D03/D09/D10/
D11/D21/D26, D02 x28, D06/D17/D30, D24/D34 (Phase G);
C+D Phase B/E/F dims incl. D22/D24/D49/D12 x3 (Phase G)
and D01 D20 (Phase B, excluded below). D16 E+F was also
zeroed in Phase G and is **not** claimed here (outside
this writer's scope). Table-only D23 x8 is modelled and
**not** claimed.

## E+F claimed-after-wiring: D13/D15/D20/D36/D44 x40 = 200

Proof per cell: `SurfaceGate::enforce_surface` /
`enforceSurface` over the real `resolve_surface` plan +
catalog row (Rust `proof_cdef_enforce.rs`, TS
`proofCdefEnforce.ts`, mirrored tests + executed
tutorial for all 40).

| WS | Claimed cells | Count |
| --- | --- | ---: |
| E01 Viewport | RM-6013 (D13), RM-6015 (D15), RM-6020 (D20), RM-6036 (D36), RM-6044 (D44) | 5 |
| E02 Scene outliner | RM-6063 (D13), RM-6065 (D15), RM-6070 (D20), RM-6086 (D36), RM-6094 (D44) | 5 |
| E03 Inspector | RM-6113 (D13), RM-6115 (D15), RM-6120 (D20), RM-6136 (D36), RM-6144 (D44) | 5 |
| E04 Timeline | RM-6163 (D13), RM-6165 (D15), RM-6170 (D20), RM-6186 (D36), RM-6194 (D44) | 5 |
| E05 Curve editor | RM-6213 (D13), RM-6215 (D15), RM-6220 (D20), RM-6236 (D36), RM-6244 (D44) | 5 |
| E06 Material graph | RM-6263 (D13), RM-6265 (D15), RM-6270 (D20), RM-6286 (D36), RM-6294 (D44) | 5 |
| E07 Rig editor | RM-6313 (D13), RM-6315 (D15), RM-6320 (D20), RM-6336 (D36), RM-6344 (D44) | 5 |
| E08 Asset browser | RM-6363 (D13), RM-6365 (D15), RM-6370 (D20), RM-6386 (D36), RM-6394 (D44) | 5 |
| E09 Script IDE | RM-6413 (D13), RM-6415 (D15), RM-6420 (D20), RM-6436 (D36), RM-6444 (D44) | 5 |
| E10 Console and debugger | RM-6463 (D13), RM-6465 (D15), RM-6470 (D20), RM-6486 (D36), RM-6494 (D44) | 5 |
| E11 Command palette | RM-6513 (D13), RM-6515 (D15), RM-6520 (D20), RM-6536 (D36), RM-6544 (D44) | 5 |
| E12 Undo and history | RM-6563 (D13), RM-6565 (D15), RM-6570 (D20), RM-6586 (D36), RM-6594 (D44) | 5 |
| E13 Autosave and recovery | RM-6613 (D13), RM-6615 (D15), RM-6620 (D20), RM-6636 (D36), RM-6644 (D44) | 5 |
| E14 Workspace and layout | RM-6663 (D13), RM-6665 (D15), RM-6670 (D20), RM-6686 (D36), RM-6694 (D44) | 5 |
| E15 Accessibility | RM-6713 (D13), RM-6715 (D15), RM-6720 (D20), RM-6736 (D36), RM-6744 (D44) | 5 |
| E16 Localization | RM-6763 (D13), RM-6765 (D15), RM-6770 (D20), RM-6786 (D36), RM-6794 (D44) | 5 |
| E17 Collaboration and review | RM-6813 (D13), RM-6815 (D15), RM-6820 (D20), RM-6836 (D36), RM-6844 (D44) | 5 |
| E18 Performance and UX | RM-6863 (D13), RM-6865 (D15), RM-6870 (D20), RM-6886 (D36), RM-6894 (D44) | 5 |
| E19 Plugin UI | RM-6913 (D13), RM-6915 (D15), RM-6920 (D20), RM-6936 (D36), RM-6944 (D44) | 5 |
| E20 Editor testing and telemetry | RM-6963 (D13), RM-6965 (D15), RM-6970 (D20), RM-6986 (D36), RM-6994 (D44) | 5 |
| F01 WASM core | RM-7013 (D13), RM-7015 (D15), RM-7020 (D20), RM-7036 (D36), RM-7044 (D44) | 5 |
| F02 WebGPU runtime | RM-7063 (D13), RM-7065 (D15), RM-7070 (D20), RM-7086 (D36), RM-7094 (D44) | 5 |
| F03 WebGL2 fallback | RM-7113 (D13), RM-7115 (D15), RM-7120 (D20), RM-7136 (D36), RM-7144 (D44) | 5 |
| F04 JS/TS API | RM-7163 (D13), RM-7165 (D15), RM-7170 (D20), RM-7186 (D36), RM-7194 (D44) | 5 |
| F05 Embed/player | RM-7213 (D13), RM-7215 (D15), RM-7220 (D20), RM-7236 (D36), RM-7244 (D44) | 5 |
| F06 Browser editor | RM-7263 (D13), RM-7265 (D15), RM-7270 (D20), RM-7286 (D36), RM-7294 (D44) | 5 |
| F07 Asset delivery | RM-7313 (D13), RM-7315 (D15), RM-7320 (D20), RM-7336 (D36), RM-7344 (D44) | 5 |
| F08 Storage and caching | RM-7363 (D13), RM-7365 (D15), RM-7370 (D20), RM-7386 (D36), RM-7394 (D44) | 5 |
| F09 Web workers | RM-7413 (D13), RM-7415 (D15), RM-7420 (D20), RM-7436 (D36), RM-7444 (D44) | 5 |
| F10 Mobile performance | RM-7463 (D13), RM-7465 (D15), RM-7470 (D20), RM-7486 (D36), RM-7494 (D44) | 5 |
| F11 Web accessibility | RM-7513 (D13), RM-7515 (D15), RM-7520 (D20), RM-7536 (D36), RM-7544 (D44) | 5 |
| F12 Security and CSP | RM-7563 (D13), RM-7565 (D15), RM-7570 (D20), RM-7586 (D36), RM-7594 (D44) | 5 |
| F13 Three.js migration | RM-7613 (D13), RM-7615 (D15), RM-7620 (D20), RM-7636 (D36), RM-7644 (D44) | 5 |
| F14 Framework adapters | RM-7663 (D13), RM-7665 (D15), RM-7670 (D20), RM-7686 (D36), RM-7694 (D44) | 5 |
| F15 Real-time interaction | RM-7713 (D13), RM-7715 (D15), RM-7720 (D20), RM-7736 (D36), RM-7744 (D44) | 5 |
| F16 XR and WebXR | RM-7763 (D13), RM-7765 (D15), RM-7770 (D20), RM-7786 (D36), RM-7794 (D44) | 5 |
| F17 Web audio/video | RM-7813 (D13), RM-7815 (D15), RM-7820 (D20), RM-7836 (D36), RM-7844 (D44) | 5 |
| F18 Live streaming | RM-7863 (D13), RM-7865 (D15), RM-7870 (D20), RM-7886 (D36), RM-7894 (D44) | 5 |
| F19 Web testing and matrix | RM-7913 (D13), RM-7915 (D15), RM-7920 (D20), RM-7936 (D36), RM-7944 (D44) | 5 |
| F20 Web deployment and observability | RM-7963 (D13), RM-7965 (D15), RM-7970 (D20), RM-7986 (D36), RM-7994 (D44) | 5 |

## C+D claimed-after-wiring: D15/D20/D27, 31 render-side WS = 92

Proof per cell: `proof_cdef_cd.rs` over the real
producer rows — D15 per-producer provenance chain, D20
per-record legacy migration checked against the produced
hash, D27 executed tutorial naming the workstream's own
producer. The 9 rm-animation rig workstreams (D05,
D08-D14, D19) are outside this writer's paths: their
D15/D20/D27 cells are **not** claimed here.

| WS | Claimed cells | Count |
| --- | --- | ---: |
| C01 Scene graph | RM-4015 (D15), RM-4020 (D20), RM-4027 (D27) | 3 |
| C02 Transform hierarchy | RM-4065 (D15), RM-4070 (D20), RM-4077 (D27) | 3 |
| C03 Geometry and mesh | RM-4115 (D15), RM-4120 (D20), RM-4127 (D27) | 3 |
| C04 Materials and PBR | RM-4165 (D15), RM-4170 (D20), RM-4177 (D27) | 3 |
| C05 Textures and samplers | RM-4215 (D15), RM-4220 (D20), RM-4227 (D27) | 3 |
| C06 Lighting | RM-4265 (D15), RM-4270 (D20), RM-4277 (D27) | 3 |
| C07 Shadows | RM-4315 (D15), RM-4320 (D20), RM-4327 (D27) | 3 |
| C08 Cameras | RM-4365 (D15), RM-4370 (D20), RM-4377 (D27) | 3 |
| C09 Culling and LOD | RM-4415 (D15), RM-4420 (D20), RM-4427 (D27) | 3 |
| C10 Instancing and batching | RM-4465 (D15), RM-4470 (D20), RM-4477 (D27) | 3 |
| C11 Render graph | RM-4515 (D15), RM-4520 (D20), RM-4527 (D27) | 3 |
| C12 WebGPU backend | RM-4565 (D15), RM-4570 (D20), RM-4577 (D27) | 3 |
| C13 WebGL2 fallback | RM-4615 (D15), RM-4620 (D20), RM-4627 (D27) | 3 |
| C14 Post-processing | RM-4665 (D15), RM-4670 (D20), RM-4677 (D27) | 3 |
| C15 Color management | RM-4715 (D15), RM-4720 (D20), RM-4727 (D27) | 3 |
| C16 Particles and effects | RM-4765 (D15), RM-4770 (D20), RM-4777 (D27) | 3 |
| C17 Terrain and environment | RM-4815 (D15), RM-4820 (D20), RM-4827 (D27) | 3 |
| C18 Text and 2D overlays | RM-4865 (D15), RM-4870 (D20), RM-4877 (D27) | 3 |
| C19 Performance and GPU memory | RM-4915 (D15), RM-4920 (D20), RM-4927 (D27) | 3 |
| C20 Renderer verification | RM-4965 (D15), RM-4970 (D20), RM-4977 (D27) | 3 |
| D01 Skeleton model | RM-5015 (D15), RM-5027 (D27) | 2 |
| D02 Skinning | RM-5065 (D15), RM-5070 (D20), RM-5077 (D27) | 3 |
| D03 Rig builder and control rigs | RM-5115 (D15), RM-5120 (D20), RM-5127 (D27) | 3 |
| D04 Auto-rigging | RM-5165 (D15), RM-5170 (D20), RM-5177 (D27) | 3 |
| D06 Retargeting | RM-5265 (D15), RM-5270 (D20), RM-5277 (D27) | 3 |
| D07 Facial rig | RM-5315 (D15), RM-5320 (D20), RM-5327 (D27) | 3 |
| D15 Physics rigid bodies | RM-5715 (D15), RM-5720 (D20), RM-5727 (D27) | 3 |
| D16 Cloth and hair | RM-5765 (D15), RM-5770 (D20), RM-5777 (D27) | 3 |
| D17 Particles and destruction | RM-5815 (D15), RM-5820 (D20), RM-5827 (D27) | 3 |
| D18 Simulation caching | RM-5865 (D15), RM-5870 (D20), RM-5877 (D27) | 3 |
| D20 Character validation | RM-5965 (D15), RM-5970 (D20), RM-5977 (D27) | 3 |

## Not claimed (honest)

- **Table-only D23 (8)**: C07 RM-4323, C12 RM-4573, C13
  RM-4623, C14 RM-4673, C17 RM-4823, C18 RM-4873, C19
  RM-4923, C20 RM-4973. `judge_table_golden` models the
  verdict (table match + named reviewer + distinct image
  hash + `hardware:` environment + approval bound to the
  judged table hash); every real case in CI is Pending /
  countable=false. Human/hardware verdict still owed.
- **D36 network transport**: queue + sink flush is a
  local transport interface. No hosted collector, TLS or
  consent UI is claimed; D36 counts, if at all, as
  opt-in gate + bounded queue + redacted event shape
  enforced on the surface.
- **E+F D16** (zeroed Phase G), all other uncounted
  E+F/C+D dimensions, D50 named owners, hardware D12,
  real-display/screen-reader verdicts: unchanged.
- **Rig-side C+D** D15/D20/D27 (9 WS): needs the
  rm-animation mirror by its owner/integrator.

## Integrator wiring

1. `crates/rm-web/src/lib.rs`: `pub mod proof_cdef_enforce;`
   `crates/rm-render/src/lib.rs`: `pub mod proof_cdef_cd;`
2. Route the live surface path (EfSurfacePanel / host
   check) through `SurfaceGate::enforce_surface` so
   enforcement is executed, not just tested; archive an
   audit + tutorial report line per host in CI.
3. CI fmt/clippy/test + vitest green on the exact commit,
   then adjudicate 0..=292 conservatively; retire nothing
   (no overlap with counted cells).
