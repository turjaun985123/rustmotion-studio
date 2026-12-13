# Release, compatibility & deprecation model (H03/H13; code: trust_release.rs, trust_audit.rs)

Complements security release gates and product release
policy docs with evaluable machinery.

## Rules encoded
- Semver with prerelease ordering (release > its
  prereleases); leading zeros and partial versions rejected.
- Channels: stable (security fixes, current+previous major
  supported), beta (90-day window), nightly (14-day,
  unsupported for production).
- Deprecation: removal only in a later major, >= 90 days
  after announcement, migration guide required.
- Compatibility matrix is generated for every surface x
  version; unmeasured cells read `Unknown`, never
  `Compatible`. Breaking surfaces are extracted for release
  notes.
- Release checklist: required items need evidence or an
  unexpired, reasoned waiver approved by someone other than
  the item owner. Evidence bundles require SBOM, provenance,
  test report, changelog, compat matrix — SBOM and
  provenance are **non-waivable**.
- Rollback plans need an older target, usable steps, a
  backup-restore step when migration is irreversible, and a
  drill within 180 days. Release attestations must name CI
  as builder (not a workstation) and name their inputs;
  custody chains with gaps are findings.
