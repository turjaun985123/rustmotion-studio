# Release policy & readiness checklist (RM-1973, RM-1975, RM-1978, RM-1997, RM-1999)

## Channels (RM-1973)
| Channel | Meaning | Gate |
| --- | --- | --- |
| stable | Tagged release (v0.1.0 exists) | Full checklist below, CI green on the tag commit |
| beta | Release candidate from a release branch | Checklist minus announcement; known-limits list mandatory |
| nightly | CI artifact from main | CI green only; no support window, no upgrade promise |
A channel name is a promise about the gate, not a marketing label.
Nightly artifacts must be labelled with commit + date and must
never overwrite a stable asset name.

## Changelog (RM-1975)
`CHANGELOG.md`, structured: Unreleased section always present;
per release — Added / Changed / Fixed / Removed / Known limits,
with breaking entries naming their versioning surface
(`product-migration-deprecation.md`). The ledger
(`PROGRAM_STATUS.md`) records proof; the changelog records user
impact. Neither substitutes for the other.

## Signed updates (RM-1978) — specification, not yet shipped
- Release artifacts carry checksums in the release manifest;
  signing key + verification instructions published before any
  auto-update exists. Until then: manual download + checksum
  verification is the update path; no silent self-update.
- Updates preserve projects and plugin compatibility: installer/
  updater never writes inside user project directories; plugin
  API compatibility is checked and reported before upgrade.
- Rollback: previous stable remains downloadable; downgrade
  warning if project files use a newer format version.

## Proof-carrying artifacts (RM-1999)
Every released artifact ships a manifest containing: source commit
hash, build identity (CI run id, toolchain), artifact SHA-256,
bundled asset inventory with hashes and licenses, docs tree hash,
and verification instructions a user can run offline (checksum +
tutorial steps 2-4). Render outputs already follow this pattern
(`render-manifest.json`, hashed template asset inventory); release
artifacts must meet the same bar. An artifact without a manifest
is a nightly, whatever its filename says.

## Release-readiness checklist (RM-1997)
Copy into the release PR; every box needs evidence, not memory.
- [ ] CI green on the exact tag commit, both jobs, run id recorded
- [ ] Ledger updated: items claimed == items CI-proven, limits listed
- [ ] Changelog release section written, breaking surfaces named
- [ ] Migration guides + compat fixtures for every breaking change
- [ ] Security: dependency/SBOM refresh, secret scan clean, vuln
      policy contact current (`product-community-governance.md`)
- [ ] Docs: map links resolve, tutorials match CLI, capability
      matrix re-checked against ledger, unverified items still
      labelled unverified (Vega 7 / real-display until proven)
- [ ] Templates/examples validate + preview stills human-inspected
- [ ] Artifacts: manifest + checksums + verification instructions
- [ ] Rollback: previous stable identified, downgrade notes written
- [ ] Announcement states limits honestly; no GPU/perf claims
      beyond recorded measurements
