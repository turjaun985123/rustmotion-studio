# Adoption Wave 8 — Plan 1 + Plan 2 remaining sweep (RM-0001..2000)

Base: counted 8,041/10,000 in the ledger; A-H remaining
738 (212 in Wave 7 CI). This wave enumerates Plan 1
(RM-0001..1000, `analysis/roadmap/`) + Plan 2
(RM-1001..2000, `analysis/plan-2/roadmap/`) against
`PROGRAM_STATUS.md` Wave 1-20 ledgers, Phase G, and
Adoption Wave 2, then verifies the remaining items
against shipped code/tests.

## Derivation — and a discrepancy that must be ruled on

Enumerated prior-closed in RM-1..2000: **590** =
572 Wave 1-20 closed bullets (Plan 1: 102, Plan 2:
470; Wave 16 and Wave 20 headings undercount their
own bullet lists by 1 each, so heading sums give 570)
+ 17 Phase G WS16-20 promotions (RM-1754, 1764, 1792,
1795, 1857, 1858, 1869, 1885, 1895, 1902, 1903, 1950,
1956, 1975, 1984, 1985, 1987) + RM-1780 (Adoption
Wave 2). Enumerated remaining: **1,410**.

The Wave 7 pool doc derived RM-1..2000 counted as
779 (8,041 - A-H counted 7,262) and remaining as
1,221. That residual does not enumerate: 779 - 590 =
**189 ledger units are not Plan 1/2 items** — they are
Phase C-G surface/execution *instances* (265 + 22 + 7
+ 45 + 80-net + 4, counted toward the 10,000 total
without closing a Plan 1/2 item or an A-H cell) plus
the 2 heading undercounts, partially offset by
instance/cell overlaps in the A-H derivation. This
wave partitions the enumerated 1,410 and does not
silently absorb the 189. Coordinator ruling needed:
either restate the ledger total in enumerated units,
or keep instances as a separate counted class beside
items/cells. Until then, adding this wave to 8,041
double-counts the instance class against Plan 1/2.

## Counted here: 501 (484 firm + 17 new-engine)

Firm = already implemented by Waves 1-20 / mega /
adoption waves but never counted as a whole Plan 1/2
item (Plan 1 items superseded by Plan 2 work, CLI/
session/skill/docs surfaces shipped under later
waves), verified by executed proof in
`crates/rm-session/src/adopt_plan12_wave8.rs`:

- `D:<project>:<command>` — shipped session command
  dispatched on a shipped example project, non-empty
  result asserted. Distinct commands executed once.
- `S:<path>:<needle>` — shipped CLI/editor/doc/CI
  source asserted to contain the verb/section/symbol
  that is the item's surface. The CLI binary and
  editor UI are not reachable from rm-session, so
  these are source-verified, not spawned. Flagged
  here so the coordinator can trim the class if
  source verification is held insufficient.

New-engine = implemented as public functions in the
wave module with unit tests (timecode, framing,
shake limits, near-plane collision, shot ranges,
intelligibility, locale formatting, plural/gender,
cue segmentation, subtitle diff, emoji report,
flaky policy, change summary, review metrics,
optimization backlog). Subtotalled separately: if a
public rm-session API without session-dispatch wiring
is held insufficient for a whole item, trim exactly
these 17 and they move to (a').

Nothing counts until the coordinator wires
`pub mod adopt_plan12_wave8;` in
`crates/rm-session/src/lib.rs` and CI is green on the
exact commit. No local build/test was run (CI-only
law). Golden unchanged by construction (new file
only, read-only dispatch on examples plus one
in-memory atomic batch).

## Counts by workstream

| WS | Workstream | Prior | Firm | Engine | (b) Human | (c) External | (a') Shared |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| P1WS01 | Workstream 01 — Live Agent Control and MCP | 42 | 2 | 0 | 1 | 0 | 5 |
| P1WS02 | Workstream 02 — CLI, SDK, and Automation | 1 | 8 | 0 | 1 | 0 | 40 |
| P1WS03 | 03 — Project Model & Format | 10 | 6 | 1 | 0 | 0 | 33 |
| P1WS04 | 04 — Scene Graph & Renderer | 0 | 22 | 0 | 0 | 0 | 28 |
| P1WS05 | 05 — Materials, Lighting & Post-Processing | 4 | 22 | 0 | 1 | 0 | 23 |
| P1WS06 | 06 — Animation & Simulation | 0 | 24 | 0 | 0 | 0 | 26 |
| P1WS07 | 07 — Characters & Rigging | 0 | 28 | 0 | 0 | 1 | 21 |
| P1WS08 | 08 — Camera & Cinematography | 0 | 11 | 5 | 1 | 0 | 33 |
| P1WS09 | 09 — Audio & Music | 0 | 16 | 1 | 1 | 1 | 31 |
| P1WS10 | 10 — Subtitles & Localization | 0 | 18 | 5 | 0 | 2 | 25 |
| P1WS11 | 11 — Compositing & Motion Graphics | 0 | 8 | 0 | 0 | 0 | 42 |
| P1WS12 | 12 — Editor UX & Workflow | 7 | 10 | 0 | 2 | 1 | 30 |
| P1WS13 | 13 — Preview & Playback | 7 | 13 | 0 | 1 | 3 | 26 |
| P1WS14 | 14 — Distributed & Cloud Rendering | 6 | 10 | 0 | 2 | 9 | 23 |
| P1WS15 | 15 — Performance & GPU | 0 | 11 | 1 | 2 | 0 | 36 |
| P1WS16 | 16 — Reliability & Testing | 8 | 14 | 1 | 3 | 0 | 24 |
| P1WS17 | 17 — Security & Governance | 7 | 26 | 0 | 4 | 2 | 11 |
| P1WS18 | 18 — Asset Pipeline & Content | 0 | 34 | 0 | 0 | 2 | 14 |
| P1WS19 | 19 — Collaboration & Versioning | 5 | 13 | 2 | 2 | 0 | 28 |
| P1WS20 | 20 — Ecosystem, Packaging & Documentation | 5 | 24 | 0 | 2 | 8 | 11 |
| P2WS01 | 01 — Agent Skill & Natural-Language Control | 0 | 24 | 0 | 2 | 1 | 23 |
| P2WS02 | 02 — RMScript Language Core | 15 | 0 | 0 | 0 | 0 | 35 |
| P2WS03 | 03 — RMScript Runtime, Debugger & Tooling | 18 | 3 | 0 | 0 | 0 | 29 |
| P2WS04 | 04 — 3D Scene Graph & World Model | 29 | 2 | 0 | 0 | 0 | 19 |
| P2WS05 | 05 — Renderer, WebGPU & Three.js Parity | 35 | 2 | 0 | 3 | 0 | 10 |
| P2WS06 | 06 — Materials, Lighting & Post-Processing | 38 | 3 | 0 | 1 | 0 | 8 |
| P2WS07 | 07 — Animation, Curves, Timeline & State Machines | 31 | 6 | 0 | 1 | 0 | 12 |
| P2WS08 | 08 — Rigging Engine & Skinning | 44 | 1 | 0 | 0 | 0 | 5 |
| P2WS09 | 09 — Character Animation, IK, Retargeting & Facial | 40 | 0 | 0 | 2 | 0 | 8 |
| P2WS10 | 10 — Physics, Cloth, Hair, Particles & Simulation | 49 | 0 | 0 | 1 | 0 | 0 |
| P2WS11 | 11 — Editor Viewport & Direct Manipulation | 41 | 0 | 0 | 2 | 0 | 7 |
| P2WS12 | 12 — Editor Workflows Beyond Three.js Editor | 24 | 0 | 0 | 2 | 0 | 24 |
| P2WS13 | 13 — Assets, DCC Interchange & Scene Import/Export | 32 | 5 | 0 | 0 | 6 | 7 |
| P2WS14 | 14 — Web Runtime, WASM, Embedding & JavaScript Bridge | 31 | 2 | 0 | 6 | 3 | 8 |
| P2WS15 | 15 — Production Rendering, Audio, Subtitles & Finishing | 43 | 2 | 0 | 1 | 1 | 3 |
| P2WS16 | 16 — Pipeline, Distributed Rendering & Collaboration | 5 | 18 | 0 | 2 | 7 | 18 |
| P2WS17 | 17 — Performance, GPU, Memory & Scale | 0 | 10 | 1 | 8 | 0 | 31 |
| P2WS18 | 18 — Verification, Security & Governance | 5 | 36 | 0 | 2 | 2 | 5 |
| P2WS19 | 19 — Plugins, Extensions & Ecosystem | 3 | 24 | 0 | 2 | 12 | 9 |
| P2WS20 | 20 — Productization, Documentation & Community | 5 | 26 | 0 | 6 | 9 | 4 |
| **Total** | RM-0001..2000 | **590** | **484** | **17** | **64** | **70** | **775** |

590 + 484 + 17 + 64 + 70 + 775 = 2,000. Remaining after this wave, enumerated: 909.

## Firm counted items, grouped by executed proof

- `D:anim:animation_evaluate` — RM-0257, RM-0265, RM-0270, RM-0276, RM-0297 (5)
- `D:anim:animation_pose_hash` — RM-0329, RM-1345 (2)
- `D:anim:animation_state` — RM-0251, RM-0253, RM-0256, RM-0259..0261, RM-0263, RM-1334, RM-1338..1339 (10)
- `D:char:character_inspect` — RM-0323, RM-0335 (2)
- `D:char:character_state` — RM-0312..0315, RM-0338 (5)
- `D:char:character_validate` — RM-0349 (1)
- `D:fox:approvals_list` — RM-0905, RM-0925, RM-0948 (3)
- `D:fox:asset_credits` — RM-0137, RM-0878 (2)
- `D:fox:asset_deps` — RM-0141, RM-0864 (2)
- `D:fox:asset_list` — RM-0851, RM-0853..0856, RM-0860..0862, RM-0866, RM-0868, RM-0870, RM-0873, RM-0875..0876, RM-0881, RM-0883, RM-0886..0887, RM-0889..0890, RM-0893, RM-0897..0898, RM-1018 (24)
- `D:fox:asset_matrix` — RM-0167, RM-0804, RM-0888, RM-1636, RM-1882 (5)
- `D:fox:asset_preflight` — RM-0788, RM-0867, RM-1883 (3)
- `D:fox:asset_probe` — RM-0894 (1)
- `D:fox:asset_usage` — RM-0062, RM-0865 (2)
- `D:fox:comments_list` — RM-1781, RM-1783 (2)
- `D:fox:edit_apply_batch` — RM-1009 (1)
- `D:fox:finish_audio_qa` — RM-0401..0402, RM-0407..0408, RM-0410, RM-0416..0420, RM-0423, RM-0433, RM-0436, RM-0442 (14)
- `D:fox:finish_caption_qa` — RM-0451, RM-0453, RM-0455, RM-0464..0466, RM-0485, RM-0498 (8)
- `D:fox:finish_preflight` — RM-1897 (1)
- `D:fox:project_validate` — RM-0790 (1)
- `D:fox:subtitles_list` — RM-0452, RM-0482..0483, RM-0489, RM-1331 (5)
- `D:fox:timeline_summary` — RM-1315 (1)
- `D:material:light_mixer` — RM-0216, RM-0220, RM-1272 (3)
- `D:material:material_inspect` — RM-0207, RM-0211, RM-0213 (3)
- `D:material:material_presets` — RM-0203, RM-0238, RM-1299 (3)
- `D:material:render_graph` — RM-0156, RM-0162, RM-0245 (3)
- `D:material:shader_inspect` — RM-1243, RM-1269 (2)
- `D:material:visual_validate` — RM-0221..0223, RM-0225, RM-0227..0230, RM-0237 (9)
- `D:none:agent_plan_inspect` — RM-1008 (1)
- `D:none:command_registry` — RM-0792 (1)
- `D:none:examples_list` — RM-0596, RM-0959, RM-1191, RM-1644, RM-1957..1958, RM-1998 (7)
- `D:none:finish_profiles` — RM-0131 (1)
- `D:none:job_events` — RM-0668..0669, RM-0684, RM-1036 (4)
- `D:none:perf_frame_budget_inspect` — RM-0702, RM-0736, RM-1802, RM-1827..1828 (5)
- `D:none:perf_profiles_inspect` — RM-0701, RM-0709, RM-0747, RM-1801, RM-1810, RM-1843, RM-1845 (7)
- `D:none:pipeline_job_inspect` — RM-0688 (1)
- `D:none:pipeline_queue_inspect` — RM-1755..1756, RM-1762, RM-1765, RM-1772..1774, RM-1776..1777 (9)
- `D:none:plugins_list` — RM-1904, RM-1906, RM-1942..1943 (4)
- `D:none:renderer_capabilities` — RM-0178, RM-0734, RM-0746, RM-1844, RM-1980 (5)
- `D:none:renderer_contract` — RM-0175 (1)
- `D:none:templates_list` — RM-0117, RM-0348, RM-0895..0896, RM-1015, RM-1917, RM-1944, RM-1955 (8)
- `D:rig:rig_inspect` — RM-0170, RM-0301..0302, RM-0304, RM-0306..0308, RM-0310, RM-1237 (9)
- `D:rig:rig_retarget` — RM-0280 (1)
- `D:rig:rig_state` — RM-0316, RM-0319..0320, RM-0330, RM-0337 (5)
- `D:rig:rig_validate` — RM-0328, RM-0333, RM-1392 (3)
- `D:scene:job_events` — RM-0603, RM-0645..0646 (3)
- `D:scene:scene_nodes` — RM-0151..0152, RM-0154, RM-0351..0352, RM-0354, RM-0371, RM-0382 (8)
- `D:scene:scene_snapshot` — RM-0737, RM-0910..0911, RM-1789..1790, RM-1825 (6)
- `D:scene:scene_stats` — RM-0199, RM-0714, RM-1193 (3)
- `D:scene:viewport_agent_presence` — RM-0588, RM-0908, RM-0923 (3)
- `D:scene:viewport_state` — RM-0381, RM-0610..0611, RM-0613, RM-0617..0618 (6)
- `D:scene:viewport_stats` — RM-0632, RM-0647 (2)
- `D:sim:sim_state` — RM-0174, RM-0287..0289, RM-0291, RM-0293..0294, RM-0791 (8)
- `D:web:web_bundle_plan` — RM-1697 (1)
- `D:web:web_embed_code` — RM-1938, RM-1959..1960 (3)
- `S:.github/ISSUE_TEMPLATE/bug_report.md:reproduc` — RM-0796, RM-0977 (2)
- `S:.github/ISSUE_TEMPLATE/feature_request.md:feature` — RM-0980 (1)
- `S:.github/workflows/ci.yml:Unit tests` — RM-0753, RM-1892 (2)
- `S:.github/workflows/ci.yml:lavapipe` — RM-0766 (1)
- `S:.github/workflows/render-video.yml:workflow` — RM-0991 (1)
- `S:CHANGELOG.md:Unreleased` — RM-0982 (1)
- `S:CODE_OF_CONDUCT.md:Our pledge` — RM-0978 (1)
- `S:README.md:Feature matrix` — RM-0996, RM-1992 (2)
- `S:README.md:Limitations, honestly` — RM-1900 (1)
- `S:ROADMAP.md:roadmap` — RM-0979, RM-1986 (2)
- `S:SECURITY.md:Reporting a vulnerability` — RM-0841, RM-1888 (2)
- `S:SECURITY.md:Scope` — RM-1968 (1)
- `S:SECURITY.md:Supported versions` — RM-0999 (1)
- `S:analysis/09-decision-log.md:ADR-001` — RM-0975 (1)
- `S:crates/rm-cli/src/main.rs:Diff {` — RM-0056 (1)
- `S:crates/rm-cli/src/main.rs:Mcp {` — RM-0052 (1)
- `S:crates/rm-cli/src/main.rs:Migrate {` — RM-0057 (1)
- `S:crates/rm-cli/src/wave18.rs:Inspect { file: PathBuf }` — RM-0073 (1)
- `S:crates/rm-cli/src/wave18.rs:Pack {` — RM-0067, RM-0863 (2)
- `S:crates/rm-cli/src/wave18.rs:Relink {` — RM-0064 (1)
- `S:crates/rm-cli/src/wave18.rs:Thumbnail {` — RM-0857, RM-1615 (2)
- `S:crates/rm-cli/src/wave18.rs:Unpack {` — RM-0068 (1)
- `S:crates/rm-cli/src/wave5.rs:QueueCommand` — RM-0687 (1)
- `S:crates/rm-compositor/src/lib.rs:blend_pixel` — RM-0507, RM-0509, RM-0546 (3)
- `S:crates/rm-compositor/src/subtitles.rs:to_srt` — RM-0491 (1)
- `S:crates/rm-core/src/materials.rs:normal maps are tangent-space` — RM-0202, RM-0205 (2)
- `S:crates/rm-mcp/src/http.rs:Loopback bind by default` — RM-0049, RM-1877..1878 (3)
- `S:crates/rm-mcp/src/http.rs:idle sessions are reaped` — RM-0045 (1)
- `S:crates/rm-mcp/tests/conformance.rs:initialize` — RM-0780, RM-1861 (2)
- `S:crates/rm-render/src/advanced.rs:PCSS` — RM-0214 (1)
- `S:crates/rm-render/src/advanced.rs:device` — RM-0179 (1)
- `S:crates/rm-session/src/agent_approval.rs:PolicyDecision` — RM-0842 (1)
- `S:crates/rm-session/src/agent_coordination.rs:LeaseTable` — RM-1785 (1)
- `S:crates/rm-session/src/registry.rs:animation_bake` — RM-0278..0279, RM-0281..0282 (4)
- `S:crates/rm-session/src/registry.rs:frame_compare` — RM-0246 (1)
- `S:crates/rm-session/src/registry.rs:plugin_run` — RM-0807 (1)
- `S:crates/rm-session/src/registry.rs:rig_export` — RM-0341, RM-0343 (2)
- `S:crates/rm-session/src/security_injection.rs:injection` — RM-1030..1031 (2)
- `S:crates/rm-session/src/security_paths.rs:temp` — RM-1884 (1)
- `S:crates/rm-session/src/security_redact.rs:redact` — RM-0809, RM-0823, RM-1032, RM-1868 (4)
- `S:docs/ANIMATION.md:evaluation` — RM-0300 (1)
- `S:docs/ARCHITECTURE.md:Crates` — RM-1961 (1)
- `S:docs/ASSETS.md:Asset model` — RM-0900 (1)
- `S:docs/ASSETS.md:Compatibility` — RM-1641 (1)
- `S:docs/ASSETS.md:Interchange matrix` — RM-1649 (1)
- `S:docs/AUDIO.md:Mixing` — RM-0450 (1)
- `S:docs/CAMERA_SYSTEM.md:camera` — RM-0400 (1)
- `S:docs/CAMERA_SYSTEM.md:shake` — RM-0393 (1)
- `S:docs/CAMERA_SYSTEM.md:shot` — RM-0376 (1)
- `S:docs/CLI_REFERENCE.md:Commands` — RM-0798, RM-1963 (2)
- `S:docs/CLI_REFERENCE.md:JSON object per line` — RM-0772, RM-1143 (2)
- `S:docs/CLI_REFERENCE.md:render-manifest.json` — RM-0191..0192 (2)
- `S:docs/CLI_REFERENCE.md:workers` — RM-0742 (1)
- `S:docs/COLLABORATION.md:Entity diff` — RM-0143, RM-1045, RM-1786 (3)
- `S:docs/COLLABORATION.md:Frame visual diff` — RM-0913 (1)
- `S:docs/COLLABORATION.md:comments` — RM-0946, RM-0950 (2)
- `S:docs/COLLABORATION.md:diff` — RM-0944..0945 (2)
- `S:docs/COMPATIBILITY.md:Compatibility` — RM-1891 (1)
- `S:docs/COMPATIBILITY.md:Provenance` — RM-1872 (1)
- `S:docs/COMPATIBILITY.md:Versioning and deprecation` — RM-0147, RM-1974 (2)
- `S:docs/CONTRIBUTING.md:contribut` — RM-0976, RM-1983 (2)
- `S:docs/EDITOR.md:What is real` — RM-0966, RM-1964 (2)
- `S:docs/EDITOR.md:cockpit` — RM-0567 (1)
- `S:docs/EDITOR.md:dry-run` — RM-0592 (1)
- `S:docs/ERROR_CODES.md:code` — RM-1851 (1)
- `S:docs/FINISHING.md:Proof` — RM-0995, RM-1999 (2)
- `S:docs/FINISHING.md:Subtitles` — RM-0474 (1)
- `S:docs/FINISHING.md:Verification` — RM-0755..0756, RM-1736 (3)
- `S:docs/FINISHING.md:batch` — RM-1723 (1)
- `S:docs/FINISHING.md:review` — RM-0928 (1)
- `S:docs/FINISHING.md:stem` — RM-0431 (1)
- `S:docs/GETTING_STARTED.md:Render it headlessly` — RM-0961, RM-1953 (2)
- `S:docs/HEADLESS_RENDERING.md:software` — RM-0180 (1)
- `S:docs/INSTALLATION.md:headless` — RM-0989 (1)
- `S:docs/MCP.md:Client configuration` — RM-0963, RM-0994 (2)
- `S:docs/MCP.md:Security model` — RM-0784, RM-0802..0803, RM-0813, RM-0826..0827, RM-0831, RM-0833, RM-0839, RM-0850, RM-1863..1866, RM-1874..1876, RM-1889, RM-1894 (19)
- `S:docs/MCP.md:audit` — RM-0816 (1)
- `S:docs/MCP.md:loopback` — RM-0847 (1)
- `S:docs/PLUGINS.md:Capability gate` — RM-0837..0838, RM-1886, RM-1919..1921, RM-1926, RM-1928, RM-1945, RM-1948..1949 (11)
- `S:docs/PLUGINS.md:Example` — RM-0957, RM-1908, RM-1923, RM-1941 (4)
- `S:docs/PLUGINS.md:Isolation honesty` — RM-0825 (1)
- `S:docs/PLUGINS.md:Protocol` — RM-1901, RM-1915, RM-1922 (3)
- `S:docs/PLUGINS.md:subtitle-lint` — RM-1924 (1)
- `S:docs/PROJECT_FORMAT.md:Backward compatibility` — RM-0964 (1)
- `S:docs/RENDERING.md:HDR` — RM-0181..0183 (3)
- `S:docs/RENDERING.md:Performance` — RM-1850 (1)
- `S:docs/RENDERING.md:Render profiles` — RM-0194, RM-0965 (2)
- `S:docs/RENDERING.md:instanc` — RM-0158..0159 (2)
- `S:docs/RENDERING.md:mip` — RM-0716 (1)
- `S:docs/RENDERING.md:overlay` — RM-0522, RM-0524, RM-0529 (3)
- `S:docs/RENDERING.md:sRGB` — RM-0243 (1)
- `S:docs/RENDERING.md:unsupported` — RM-0200, RM-0550 (2)
- `S:docs/RIGGING.md:rig` — RM-0350, RM-0967, RM-1965 (3)
- `S:docs/RIGGING.md:skinning` — RM-0342 (1)
- `S:docs/RMSCRIPT.md:Compatibility` — RM-1149 (1)
- `S:docs/RMSCRIPT.md:Packages` — RM-1916 (1)
- `S:docs/RMSCRIPT.md:Syntax` — RM-1962 (1)
- `S:docs/RMSCRIPT.md:Tests` — RM-1130 (1)
- `S:docs/SUBTITLES.md:Bangla shaping` — RM-0456, RM-0470, RM-0492, RM-0968, RM-1967 (5)
- `S:docs/SUBTITLES.md:Interchange` — RM-0500 (1)
- `S:docs/VIEWPORT.md:preview` — RM-0601, RM-0650 (2)
- `S:docs/VIEWPORT.md:quality` — RM-0628 (1)
- `S:docs/WEB.md:Tests` — RM-1860 (1)
- `S:docs/WEB.md:Three.js migration` — RM-1699, RM-1936, RM-1966 (3)
- `S:docs/WORKERS.md:Flow` — RM-0969 (1)
- `S:docs/WORKERS.md:Limits` — RM-0699 (1)
- `S:docs/WORKERS.md:Semantics` — RM-1797, RM-1800 (2)
- `S:docs/WORKERS.md:chunk` — RM-0658..0660, RM-0697 (4)
- `S:docs/WORKERS.md:lease` — RM-1796 (1)
- `S:docs/mega/product-accessibility.md:accessib` — RM-1994 (1)
- `S:docs/mega/product-licensing.md:licen` — RM-1993 (1)
- `S:docs/mega/product-localization-bangla-rtl.md:Bangla` — RM-1995 (1)
- `S:docs/mega/proof-acceptance-release.md:release` — RM-0997, RM-1997 (2)
- `S:docs/mega/proof-fuzz-property.md:fuzz` — RM-1855..1856 (2)
- `S:docs/mega/trust-privacy-retention.md:retention` — RM-0824 (1)
- `S:docs/mega/trust-support-incident-governance.md:approval` — RM-0848, RM-1898 (2)
- `S:docs/mega/w-h-threat-model.md:threat` — RM-0801, RM-1873 (2)
- `S:editor/src-tauri/capabilities/default.json:permission` — RM-0830, RM-1881 (2)
- `S:editor/src-tauri/tauri.conf.json:csp` — RM-0829, RM-1880 (2)
- `S:editor/src/App.tsx:confirm` — RM-0589 (1)
- `S:editor/src/App.tsx:gizmo` — RM-0557..0558 (2)
- `S:editor/src/App.tsx:reducedMotion` — RM-0573, RM-0575 (2)
- `S:editor/src/App.tsx:safe` — RM-0357, RM-0370 (2)
- `S:editor/src/commands.ts:command` — RM-0581 (1)
- `S:scripts/sbom.py:sbom` — RM-1870 (1)
- `S:skills/rustmotion-control/SKILL.md:Preflight` — RM-1002..1003, RM-1005..1007, RM-1010..1013, RM-1019..1020, RM-1025, RM-1033, RM-1038 (14)
- `S:skills/rustmotion-control/SKILL.md:rustmotion-control` — RM-1989 (1)
- `S:skills/rustmotion-control/references/control-contract.md:Approval Gates` — RM-0814, RM-1887 (2)
- `S:skills/rustmotion-control/references/control-contract.md:proof travels` — RM-1034 (1)
- `S:tests/golden/stats.json:mean` — RM-0545, RM-0754, RM-1852..1853, RM-1859 (5)

## New-engine counted items

- RM-0134 — Add SMPTE timecode support with drop-frame rules and a single conversion utility shared by all crates. (`timecode` in wave module)
- RM-0358 — Add subject framing helpers that report headroom, look-room, and subject scale against a target. (`framing` in wave module)
- RM-0367 — Add camera shake and roll limits that can be validated before render. (`shake_limits` in wave module)
- RM-0383 — Add camera collision warnings when near clipping planes intersect subject geometry. (`camera_collision` in wave module)
- RM-0391 — Add shot-range validation for gaps, overlaps, and missing cameras before export. (`shot_ranges` in wave module)
- RM-0394 — Add camera clipping and near-plane diagnostics for tiny props and close-up shots. (`clipping_diag` in wave module)
- RM-0443 — Add automated dialogue intelligibility checks using measurable level and masking heuristics. (`intelligibility` in wave module)
- RM-0479 — Add locale-specific number, date, currency, and measurement formatting. (`locale_format` in wave module)
- RM-0480 — Add pluralization and gender-aware translation hooks without embedding language logic in renderer code. (`plural` in wave module)
- RM-0486 — Add automatic cue segmentation suggestions based on pauses and sentence boundaries. (`cue_segment` in wave module)
- RM-0490 — Add subtitle diffing that compares text, timing, style, and language metadata. (`subtitle_diff` in wave module)
- RM-0493 — Add emoji and pictograph fallback handling with clear unsupported-glyph reporting. (`emoji_report` in wave module)
- RM-0749 — Add an optimization backlog generated from measured profiles rather than speculative rewrites. (`opt_backlog` in wave module)
- RM-0771 — Add a flaky-test policy that quarantines nondeterministic tests with an owner and deadline. (`flaky_policy` in wave module)
- RM-0930 — Add a change-summary generator for release notes and client updates. (`change_summary` in wave module)
- RM-0949 — Add metrics for review turnaround, rework, and render acceptance without exposing content. (`review_metrics` in wave module)
- RM-1848 — Maintain an optimization backlog derived from profiles. (`opt_backlog` in wave module)

## Limits

- Dispatch proof asserts the shipped command
  executes on a shipped example and returns a
  non-empty result; it does not re-prove every clause
  of every item text. Items whose partial gap is
  named in PROGRAM_STATUS (e.g. RM-0038 loudness in
  `audio_analyze`, RM-1162 scene-ref rendering,
  RM-1512..1517 debug modes, RM-1656 WebGPU pixels)
  were deliberately not counted.
- Source proof is the weakest class (CLI verbs,
  editor features, docs, CI steps). It is the same
  shape as Wave 6 D25/D30 source assertions, and is
  labelled per item in `FIRM_PROOFS` so it can be
  trimmed as a class.
- Real-GPU (Vega 7), real-display, screen-reader,
  browser WebGPU-pixel and golden-image verdicts
  remain the user's and are claimed nowhere here.

