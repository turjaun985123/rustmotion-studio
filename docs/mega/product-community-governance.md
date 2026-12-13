# Community, contribution & governance (RM-1983..RM-1988; Plan 3 H09)

Canonical contribution mechanics: `docs/CONTRIBUTING.md` (CI is the
judge, golden-image procedure, asset licensing). This page adds
the per-area guides and the governance texts. Note: GitHub reads
`CODE_OF_CONDUCT.md` / `SECURITY.md` / `.github/ISSUE_TEMPLATE/`
from the repo root — promoting these texts there is an
existing-tree change for the integration phase; until then this
file is the source of truth and must not be cited as if GitHub
already surfaces it.

## Contribution guides by area (RM-1983)
- **Engine** (`crates/rm-core`, `rm-animation`): format changes
  need migration guide + compat fixture
  (`product-migration-deprecation.md`); determinism is a feature —
  no wall clock, no unordered iteration in evaluation paths.
- **Renderer** (`rm-render`): golden/frame-stats procedure in
  CONTRIBUTING; llvmpipe CI proof labelled as software rendering;
  no GPU perf claims without recorded measurement.
- **Editor** (`editor/`, `rm-editor-bridge`): EN/BN strings both
  updated; screenshots inspected; real-display behaviour labelled
  unverified until a human checks it.
- **Docs** (`docs/`): one canonical file per topic
  (`product-docs-map.md`); commands in tutorials must match CLI;
  Bangla pages reviewed by a Bangla reader, not machine-passed.
- **Plugins/templates**: capability-scoped, manifest license
  truthful, assets attributed (`product-licensing.md`); template
  variables used == declared.

All areas: no local-build claims — CI green on the exact commit
is the verdict; small reviewable changes; never weaken a test to
turn CI green.

## Code of conduct (RM-1984)
We want a project where a first-time contributor from anywhere —
including Bangla-speaking creators this engine is built for — can
ask a basic question without being mocked. Therefore:
- Be respectful; critique code and ideas, never people.
- No harassment, discrimination, sexual content, doxxing, or
  sustained disruption, in issues, PRs, discussions, or chat.
- Maintainers may edit/remove content and warn, suspend, or ban
  contributors for violations, proportionate and explained.
- Report violations privately to the maintainer via GitHub;
  reports are handled confidentially, retaliation is itself a
  violation.
This is a summary in the spirit of the Contributor Covenant;
adopting the full covenant text verbatim at repo root is the
integration step.

## Vulnerability disclosure (RM-1985)
- Do **not** open a public issue for a vulnerability.
- Report privately to the maintainer (GitHub private vulnerability
  reporting if enabled on the repo, else direct contact via the
  profile). Include: affected version, reproduction, impact.
- Expect acknowledgement, a fix or mitigation plan, and credit in
  the changelog unless you prefer anonymity. Please allow a
  reasonable window before public disclosure; actively exploited
  issues jump the queue.
- Scope: CLI, MCP/session control (workspace escape, capability
  bypass), plugin sandbox, template/project parsers (untrusted
  RON/glTF), web runtime. Parser panics on untrusted input are
  security-relevant: typed errors are the contract.

## Public roadmap (RM-1986)
Roadmap of record: `ROADMAP.md` + `analysis/` plans +
`PROGRAM_STATUS.md` ledger with status labels (CI-proven /
in-progress / specified / unverified) and non-goals
(`product-positioning.md`). A roadmap item without an owner,
evidence, and proof artifact is a wish, labelled as such
(RM-2000, `product-roadmap-executable.md`).

## Issue & PR templates (RM-1987) — text ready to promote
Bug report fields: version+channel, OS, adapter (from manifest),
exact command, JSON output + exit code, minimal reproduction
project/template/script, expected vs actual, fixture attached?
Feature request fields: user outcome, non-goals, which surface
(CLI/MCP/RMScript/editor/web), proof that would close it.
PR template fields: what changed, RM ids, CI run link, docs
updated?, migration guide if breaking, limits/uncertainty stated.

## Partner integration & compatibility marks (RM-1988)
- Partners integrate through stable contracts only: CLI JSON,
  MCP tools, project format, plugin API, web embed — each
  versioned (`product-migration-deprecation.md`).
- "Compatible with RustMotion" may be claimed only against a
  named version + the conformance/compat fixtures passing;
  the mark never implies endorsement or GPU performance.
- Integration matrix entries record: partner, surface, version
  tested, evidence link, known losses. No entry, no claim.
