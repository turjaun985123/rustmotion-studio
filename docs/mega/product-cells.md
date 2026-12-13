# Product/Docs/Community slice — item & cell mapping

Phase A write-all (branch `mega/product`, base `mega-write-all` =
main `4fb8d17`, ledger 570/10,000). This file claims **evidence**,
not completion: an item/cell closes only when CI proves it and
`PROGRAM_STATUS.md` records it. Status vocabulary:
`docs-written` (this slice), `spec-only` (needs code/CI/human),
`already-existing` (grounded in repo before this slice),
`blocked-human` (needs maintainer/real-device decision).

## Files in this slice
`docs/mega/product-{positioning,tutorial-first-render,
tutorial-first-render-bn,install-paths,templates-gallery,
showcases,docs-map,migration-deprecation,release-policy,
support-runbook,community-governance,skill-evals,licensing,
accessibility,localization-bangla-rtl,adoption-metrics,
acceptance-demo,roadmap-executable,cells}.md`;
templates `templates/{product-scene,social-clip,bangla-lesson}/`
(manifest.json + project.ron, mirroring proven explainer-short
structure; variables title/accent/duration_frames).

## Plan 2 WS20 — RM-1951..2000
| Item | Status | Evidence |
| --- | --- | --- |
| 1951 positioning | docs-written | product-positioning.md |
| 1952 README rewrite | spec-only (existing-file edit, out of slice) | positioning + capability matrix ready to lift |
| 1953 first-render tutorial | docs-written EN+BN | product-tutorial-first-render{,-bn}.md |
| 1954 installer/portable/headless | spec-only; headless exists | product-install-paths.md |
| 1955 starter templates | docs-written + 3 new templates pending CI | templates-gallery; product/social/bangla templates |
| 1956 example projects | already-existing + catalogued | templates-gallery example table |
| 1957 3D showcase | already-existing + runbook | product-showcases.md |
| 1958 rigged showcase | already-existing + runbook | product-showcases.md |
| 1959 browser showcase | already-existing (Wave 19) + runbook | product-showcases.md |
| 1960 agent/MCP showcase | already-existing + runbook | product-showcases.md |
| 1961 architecture docs | already-existing | docs/ARCHITECTURE.md via product-docs-map.md |
| 1962 RMScript reference | already-existing | docs/RMSCRIPT.md via docs-map |
| 1963 API references | already-existing | CLI/MCP/WEB docs via docs-map |
| 1964 editor guide | already-existing | docs/EDITOR.md via docs-map |
| 1965 rigging guide | already-existing | docs/RIGGING.md via docs-map |
| 1966 web/Three.js guide | already-existing | docs/WEB.md via docs-map |
| 1967 production delivery | already-existing | EXPORT/AUDIO/SUBTITLES via docs-map |
| 1968 security/governance guide | docs-written (index+policy) | docs-map + community-governance |
| 1969 migration guides | docs-written policy; per-change guides future | product-migration-deprecation.md |
| 1970 versioned/offline docs | docs-written policy | product-docs-map.md |
| 1971 docs search/cross-link | docs-written (grep/RM-id index); site future | product-docs-map.md |
| 1972 doc checks automation | spec-only (CI wiring needed) | product-docs-map.md checklist |
| 1973 release channels | docs-written policy | product-release-policy.md |
| 1974 semver surfaces | docs-written policy | product-migration-deprecation.md |
| 1975 structured changelog | already-existing + policy | CHANGELOG.md, release-policy |
| 1976 container image | spec-only, not built | product-install-paths.md |
| 1977 package managers | spec-only | product-install-paths.md |
| 1978 signed updates | spec-only | product-release-policy.md |
| 1979 crash/diagnostics consent | docs-written policy | product-support-runbook.md |
| 1980 doctor command | spec-only (command not shipped) | product-support-runbook.md |
| 1981 support policy | docs-written | product-support-runbook.md |
| 1982 community channels | docs-written (GitHub of record) | support-runbook + governance |
| 1983 contribution guides | docs-written per area | product-community-governance.md |
| 1984 code of conduct | docs-written; root promotion pending | community-governance |
| 1985 vuln disclosure | docs-written; SECURITY.md promotion pending | community-governance |
| 1986 public roadmap | docs-written labels/non-goals | governance + roadmap-executable |
| 1987 issue/PR templates | docs-written text; .github promotion pending | community-governance |
| 1988 partner guidelines/marks | docs-written | community-governance |
| 1989 skill packaging | already-existing skill + packaging rules | product-skill-evals.md |
| 1990 skill evaluations | docs-written suite; runs pending | product-skill-evals.md |
| 1991 benchmark showcase | docs-written honesty rules; no new numbers | product-showcases.md |
| 1992 capability matrix | docs-written | product-positioning.md |
| 1993 licensing guidance | docs-written | product-licensing.md |
| 1994 accessibility docs/criteria | docs-written; audit blocked-human | product-accessibility.md |
| 1995 localization Bangla/RTL | docs-written; RTL unverified | product-localization-bangla-rtl.md |
| 1996 adoption metrics | docs-written definitions | product-adoption-metrics.md |
| 1997 release checklist | docs-written | product-release-policy.md |
| 1998 acceptance demo | spec/script written; CI run pending | product-acceptance-demo.md |
| 1999 proof-carrying artifacts | docs-written policy | product-release-policy.md |
| 2000 executable roadmap | docs-written contract | product-roadmap-executable.md |

## Plan 3 Domain H docs cells (cell = workstream base + dimension - 1)
Dimensions used: D01 outcome, D17 a11y/localization, D26 docs,
D27 tutorial, D28 template, D36 telemetry, D44 privacy,
D46 deprecation, D47 release gate, D48 acceptance, D49 proof,
D50 ownership/runbook. Only docs-evidence cells claimed.

| Workstream (base) | Cells claimed (docs-written) | Evidence |
| --- | --- | --- |
| H03 Release eng. (9101) | D26=RM-9126, D46=RM-9146, D47=RM-9147, D50=RM-9150 | release-policy, migration-deprecation |
| H04 Documentation (9151) | D01=RM-9151, D17=RM-9167, D26=RM-9176, D27=RM-9177, D46=RM-9196, D47=RM-9197, D50=RM-9200 | docs-map, tutorials, accessibility |
| H05 Templates/examples (9201) | D26=RM-9226, D27=RM-9227, D28=RM-9228 | templates-gallery + 3 new templates |
| H09 Community/gov. (9401) | D26=RM-9426, D50=RM-9450 | community-governance |
| H10 Support/ops (9451) | D26=RM-9476, D50=RM-9500 | support-runbook |
| H11 Licensing/business (9501) | D26=RM-9526 | licensing |
| H12 Benchmark/showcase (9551) | D26=RM-9576, D48=RM-9598, D49=RM-9599 | showcases (rules; no new benchmark) |
| H13 Compatibility (9601) | D26=RM-9626, D46=RM-9646 | migration-deprecation, positioning matrix |
| H14 Migration (9651) | D26=RM-9676, D27=RM-9677 | migration-deprecation |
| H15 Training/cert. (9701) | D26=RM-9726, D27=RM-9727, D28=RM-9728 | skill-evals, tutorials |
| H16 A11y/localization (9751) | D17=RM-9767, D26=RM-9776 | accessibility, localization-bangla-rtl |
| H17 Data privacy (9801) | D26=RM-9826, D36=RM-9836, D44=RM-9844 | adoption-metrics, support-runbook |
| H19 Adoption metrics (9901) | D26=RM-9926, D49=RM-9949 | adoption-metrics |
| H01/H02/H06/H07/H08/H18/H20 | not claimed (security/supply/plugin/marketplace/partner/incident/research slices) | — |

## Remaining / blocked / integration notes
1. `crates/rm-collab` test asserts exact template id list
   (3 ids); adding 3 templates requires updating it — existing-
   file edit for fix phase. Template validation/render in CI is
   the proof for the new templates; not run locally (law).
2. Root promotions pending: `CODE_OF_CONDUCT.md`, `SECURITY.md`,
   `.github/ISSUE_TEMPLATE/*`, README rewrite (RM-1952) —
   existing-tree changes outside this slice's disjoint scope.
3. Spec-only needing code: installer, container image, signed
   updates, `doctor` command, doc-check CI jobs, docs site search.
4. Blocked-human: Vega 7 real-GPU verdict, real-display editor +
   accessibility audit, RTL verification, showcase stills
   inspection, acceptance-demo CI run recording.
5. No invented claims: all capability statements trace to README/
   ledger/existing docs; unverified items labelled throughout.
