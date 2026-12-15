# Partner integration guidelines (RM-1935)

Local-first edition: these guidelines govern packages and
integrations distributed through the signed local index
(`crates/rm-distributed/src/local_first.rs`). There is no
partner program, certification body, or compatibility
mark issuance yet — RM-1988 stays unclaimed until one
exists.

## Package requirements

- Manifest: name (lowercase token), semver version, kind
  (`character-preset`, `plugin`, `preset`, `template`),
  SPDX license from the allowlist (MIT, Apache-2.0,
  BSD-3-Clause, CC0-1.0, CC-BY-4.0, MPL-2.0), and an
  engine compatibility range (`min_engine`..=`max_engine`).
- Every file is pinned by SHA-256 in the manifest; unsafe
  paths (`..`, absolute) are rejected by conformance.
- Character presets ship a JSON payload with a
  `character` object and must remain recognizably
  stickman per the channel identity rules.
- The conformance suite (`run_conformance`) must pass in
  full before a package can be approved or installed.

## Review and moderation

Packages enter the index as `Pending`. A reviewer moves
them `Pending -> Approved | Rejected`; approved packages
can be `Suspended` and later reinstated; rejected
packages may be resubmitted to `Pending`. No other
transitions exist, and only `Approved` packages install.
The index is signed with the catalog key; installs verify
the signature before anything is copied.

## Privacy

Install analytics record package, version, and day bucket
only — no user, host, or path fields. Telemetry and crash
reporting are consent-gated, off by default, and carry no
scene content, user text, or paths.
