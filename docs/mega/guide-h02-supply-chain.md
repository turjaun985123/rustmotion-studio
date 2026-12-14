# H02 Supply chain guide

The supply chain of RustMotion Studio is everything that
enters a build or a project from outside the tree you
authored: Rust crates from the registry, the workspace
crates themselves, project assets (models, images, audio,
fonts), templates, and plugins. This guide explains what
is inventoried today, how to inspect it with shipped
tools, and — just as plainly — what does not exist yet.
Nothing in this guide claims signed releases, a
vulnerability-scanning service, or a hosted registry;
those are blocked on maintainer decisions and external
services, and the audit in `docs/mega/fix-h-audit.md`
counts them zero until they exist.

## What is inventoried

- **Rust dependencies.** `Cargo.lock` at the repo root is
  the pinned dependency graph. Registry crates carry
  SHA-256 checksums in the lockfile; workspace crates are
  path dependencies and are labelled as such, never
  dressed up as registry packages.
- **Project assets.** Every project records its assets
  with hashes and license metadata. The credits manifest
  groups assets by license and warns when license
  metadata is missing or when an attribution-requiring
  license (CC-BY, MIT, Apache, BSD, MPL) has no author or
  attribution recorded. An asset with no license metadata
  is reported as `Unknown` — never assumed safe.
- **Templates.** The six shipped templates under
  `templates/` each carry a `manifest.json` with id,
  name, description, license and variables.
- **Plugins.** Discovered plugins carry a `plugin.json`
  manifest declaring id, version and capabilities. The
  shipped example is `plugins/subtitle-lint/`; manifest-v2
  examples live under `examples/plugins/`.

## Inspecting the supply chain with shipped tools

- `rustmotion asset licenses <project> --markdown`
  prints the credits manifest for a project's assets.
- `rustmotion asset deps <project>` reports the asset
  dependency graph plus missing/modified files;
  `rustmotion asset preflight <project>` fails (exit 2)
  on missing or broken references.
- The session/MCP commands `asset_credits`, `asset_deps`,
  `asset_preflight` and `asset_usage` expose the same
  reports to agents and the editor.
- `trust_license_inspect` classifies SPDX ids and parses
  license expressions into obligations; unrecognised ids
  classify `unknown`, never safe. Recording a
  redistribution decision for a strong-copyleft or
  unknown license requires explicit confirmation
  (`trust_license_decision_apply`).
- `rustmotion host check` runs the execution-host
  diagnostics, including the Domain H registry audit
  against the real repo tree: cell partition, gated
  documents, and an SBOM generated from the real
  `Cargo.lock` (`write_h_security::generate_sbom` /
  `audit_sbom`). Registry entries must carry checksums;
  entries missing checksums or licenses are named in the
  audit output.

## The SBOM, honestly

The SBOM generator consumes lockfile entries, sorts them
canonically, and refuses duplicate name/version pairs
with conflicting checksums. The audit reports totals,
direct dependencies, entries missing checksums, entries
missing licenses, and licenses flagged for review. That
is inventory and hygiene evidence. It is **not**
dependency scanning: no advisory database is consulted,
so a known-vulnerable crate version would not be flagged
by this tooling today. RM-1870 stays uncounted for
exactly that reason.

## Plugins and templates as supply chain

A plugin is third-party code, so discovery is not trust:

- Declared capabilities are not granted capabilities.
  `plugin_manifest_inspect` validates the manifest shape
  and reports `granted: []`; granting is a separate,
  confirmed step (`plugin_grant_apply`), and only
  declared capabilities may be granted.
- The subprocess host enforces the granted capability
  scope on every session-command callback. The shipped
  subtitle-lint plugin declares only `read`; its write
  attempt is denied with a structured
  `capability_denied` error and audit-logged.
- A disabled plugin is refused at run time
  (`plugin_disable` / `plugin_enable` persist the
  registry state). Revocation today means local disable;
  there is no hosted revocation list.
- Templates are data, not code: instantiating one copies
  files and substitutes variables. Validate before use
  with `rustmotion template validate`.

## What does not exist yet

- No release signing keys and no tagged-release proof;
  v0.2.0 remains the maintainer's decision (D47 blocked).
- No advisory/vulnerability scanning source.
- No hosted package registry, marketplace, or update
  service; nothing is downloaded by the tools above.
- No provenance attestation chain (SLSA-style) over
  build artifacts; the SBOM is generated from the
  lockfile, not signed.

## Maintainer checklist

1. Keep `Cargo.lock` committed and review checksum or
   version changes in dependency-update diffs.
2. Run `rustmotion host check` before a release cut and
   read the Domain H audit section, including SBOM
   missing-checksum/license lists.
3. Run `rustmotion asset licenses` on shipped example
   projects; resolve `Unknown` license warnings by
   recording real metadata, never by deleting the asset
   from the manifest.
4. Treat every new plugin or template as untrusted until
   its manifest, capabilities and license have been
   inspected with the commands above.
