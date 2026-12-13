# Plugin examples (manifest v2)

Sample manifests for the plugin SDK model in
`crates/rm-plugin` (Plan 2 WS19). Each `plugin.json` is a
manifest-v2 package declaration; they are embedded as test
fixtures in `crates/rm-plugin/src/manifest.rs`, so they are
guaranteed to parse and validate against the schema.

| Example | Kind | Demonstrates |
| --- | --- | --- |
| `panel-declarative/` | declarative | Editor panel + command contributions, Bangla title, activation event; no plugin code |
| `asset-importer/` | wasm | Asset adapter contribution, scoped `fs_read` |
| `agent-tool/` | wasm | Schema-validated agent/MCP tool contribution |
| `render-pass/` | wasm | Render post-effect hook with declared cost class |
| `template-pack/` | template_pack | Scene/camera/production-preset templates, zero capabilities |

Honesty: these are manifests, not runnable plugin binaries.
The WASM modules they name do not exist yet — WASM plugin
execution is a host/runtime item (RM-1909), tracked as
blocked/partial in `docs/mega/plugin-cells.md`. The runnable
Wave 5 example remains `plugins/subtitle-lint/` at the repo
root (subprocess, manifest v1, still supported).
