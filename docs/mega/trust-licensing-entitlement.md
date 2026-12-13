# Licensing & entitlement model (H11; code: trust_license.rs)

Complements `product-licensing.md` (policy) with the
evaluable model. Not legal advice.

## Invariants
- The MIT core is never entitlement-gated: `CORE_FEATURES`
  (render, edit, rmscript, export, local-plugins, templates,
  web-runtime) are allowed with no entitlement, an expired
  entitlement, anything. An entitlement record that tries to
  gate a core feature fails validation.
- Entitlements are **local-first plain data**: tier, non-core
  features (e.g. priority support), seats, issue/expiry days,
  offline grace. Evaluation is offline against a
  caller-supplied day. There is no payment integration, no
  activation server, no phone-home — and none may be added
  without a maintainer business decision recorded first.
- Expiry never stops work abruptly: Active -> Grace
  (default model: 30 days) -> Expired, and even Expired only
  loses the non-core features named in the record.

## License expressions
SPDX-style `AND`/`OR`/parentheses over identifiers (`WITH`
exceptions are rejected until modelled). Classification is
conservative: permissive / weak copyleft / strong copyleft /
proprietary / **unknown blocks redistribution**. Obligations
are the conservative union (attribution, license text, mark
changes, source disclosure, same-license). Attribution files
render deterministically (sorted by component).
