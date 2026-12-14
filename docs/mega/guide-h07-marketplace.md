# H07 Marketplace guide

There is no RustMotion marketplace today: no hosted
catalogue, no payments, no publisher accounts, no
signing service, and no download endpoint. This guide
describes the local package surface that does exist —
discovery, manifest metadata, capability grants,
lifecycle state — so publishers can prepare packages
against real contracts, and so nobody mistakes the local
surface for a store. Every marketplace-hosting,
payment, moderation-staffing and signing claim remains
blocked-external in `docs/mega/fix-h-audit.md` and is
counted zero.

## What exists: local discovery and listing

- Plugins are discovered from the workspace `plugins/`
  directory and from `<project>/plugins/`, which shadows
  the workspace root on duplicate ids. `rustmotion plugin
  list` and the session/MCP `plugins_list` command print
  the discovered set with id, name, version, declared
  capabilities and enabled state. A manifest that fails
  to parse is named in the warnings list; one broken
  package never hides the rest.
- Templates are listed the same way from `templates/`
  (`rustmotion template list`, `templates_list`), each
  with license and variables from its manifest.
- The editor mounts both listings: the Plugins bottom
  tab (installed plugins with a run affordance) and the
  Templates tab (template list plus instantiate form),
  plus the pack PluginPanel showing the plugin UI API
  version and per-plugin enable state.

## Package metadata a publisher must supply

The manifest-v2 examples under `examples/plugins/` are
the reference shapes:

- `agent-tool/` — an agent tool contribution with an
  input schema and approval flag.
- `asset-importer/` — an asset adapter contribution with
  file extensions and scoped filesystem capability.
- `panel-declarative/` — a declarative editor panel; no
  plugin code runs in the editor, the host renders the
  widget tree.
- `render-pass/` — a render hook with a declared cost
  class so the renderer can budget it per quality tier.
- `template-pack/` — scene/camera/production-preset
  templates, no executable code.

Common requirements across kinds: a
publisher-namespaced id (`publisher.name`, lowercase slug
parts), a SemVer version, a description, declared
capabilities (each with a known risk class), a license
with SPDX id and attribution, and categories/keywords
for discovery. `plugin_manifest_inspect` validates the
shape without installing anything and reports declared
capabilities with their risk; unknown capabilities or
kinds are refused.

## Trust rules that already apply locally

- **Declared is not granted.** Granting is a separate
  confirmed step (`plugin_grant_apply`); only declared
  capabilities may be granted, and high/critical-risk or
  escalating grants require explicit confirmation.
- **The host enforces the grant.** Subprocess plugins run
  behind the capability gate; every session-command
  callback is checked, denials are structured
  (`capability_denied`) and audit-logged. The shipped
  `plugins/subtitle-lint/` example proves the denial
  path with its `try_write` argument.
- **Lifecycle is explicit.** `plugin_lifecycle_apply`
  plans enable/disable/quarantine/revoke/uninstall
  transitions; revoke and uninstall require
  confirmation, and revoked is terminal except for
  uninstall. Locally, `plugin_disable` persists the
  disabled state and the host refuses to run a disabled
  plugin.
- **Licenses are classified, not assumed.**
  `trust_license_inspect` classifies SPDX ids;
  unrecognised ids are `unknown`, and recording a
  redistribution decision for strong-copyleft or unknown
  licenses needs explicit confirmation.

## What a future marketplace would still need

These are decisions and services, not code that can be
faked locally:

1. Hosting for the catalogue and package downloads, with
   integrity checksums verified on install.
2. Publisher identity and package signing keys, plus a
   revocation list the host actually consults.
3. Payment processing and revenue rules, if paid
   packages are ever offered; the MIT core is never
   gated (`trust_features_inspect` lists core features).
4. Moderation and support staffing for listings,
   disputes and takedowns.
5. Compatibility certification runs per release, beyond
   the local manifest/ABI checks that exist today.

Until those exist, distribution is: share the package
directory, the user drops it under `plugins/` or
`templates/`, inspects the manifest, grants capabilities
explicitly, and can disable it at any time. That local
contract is the honest marketplace surface, and it is
what the adoption wave counts — nothing more.
