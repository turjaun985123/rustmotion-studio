# H08 Partner integrations guide

Partner integrations connect RustMotion Studio to DCC
tools, web platforms, cloud pipelines and agent hosts
through stable contracts instead of bespoke forks. This
guide maps the contracts that exist today, how a partner
verifies against them locally, and where the boundary
of the shipped surface honestly ends. No partner
certification program, hosted cloud service or
per-partner fork exists; those remain blocked in
`docs/mega/fix-h-audit.md`. H08's plugin-boundary cell
(RM-9391) was prior-counted in Phase B on the partner
contract model; this guide is the documentation surface
(D26), not a recount.

## The integration contracts

### 1. Session command registry (editor, agents, partners)

Every mutation and query goes through one typed command
registry. `command_registry` returns the full catalogue
with category, capability class (read/write/export),
approval class and journaling per command — the same
registry the editor UI is generated from, so a partner
surface cannot bypass the session layer with UI-only
mutations. Commands are distinct, named and stable;
unknown commands are refused with a structured error,
never silently ignored.

### 2. MCP tools (agent partners)

The MCP server (`rustmotion mcp`, stdio or streamable
HTTP) mirrors session commands 1:1 as tools (ADR-002):
`initialize` negotiates the protocol version,
`tools/list` publishes the catalogue, `tools/call`
executes with structured content and `isError` verdicts.
There is no arbitrary shell-execution tool. File access
is confined to the workspace root by the session layer,
and capability scopes gate write/export tools exactly
as they gate session commands.

### 3. Asset interchange matrix (DCC partners)

`asset_matrix` (session/MCP, RMScript builtin, and
`rustmotion asset matrix`) publishes the format ×
feature × fidelity matrix: glb/gltf, obj+mtl, usda, stl,
ply and more, with honest `full` / `subset` / `none`
rows and typed-unsupported notes (for example Draco/
meshopt compression and UsdSkel). Partners plan imports
against `asset_import_plan` (staged, writes nothing),
execute with license/attribution metadata recorded, and
verify round-trips on export. Blender execution is not
available on the CI runner and is not claimed.

### 4. Web embed contract (web partners)

The web runtime panel and `web_pack_*` commands expose
the embed surface: capability-tier selection from probe
flags (`web_pack_tier_inspect`, explicitly not WebGPU
proof), WASM ABI negotiation between host and core
version lists (`web_pack_abi_inspect` — no common
version is an explicit failure), and embed policy
(`web_pack_embed_inspect`: iframe allow attribute,
cache-control, redacted URL, caption contrast check).
Bundle export is `rustmotion export-web`; the deployed
bundle is static files plus a hash manifest.

### 5. Plugin contributions (extension partners)

Partners extend through the plugin SDK surface:
manifest v2 with publisher-namespaced ids, declared
capabilities with risk classes, and typed contributions
(agent tools, asset adapters, declarative panels, render
hooks, template packs — see `examples/plugins/`).
Declared capabilities are granted separately and
enforced by the host on every callback; see
`docs/PLUGINS.md` and the H07 marketplace guide for the
local trust rules.

## Verifying an integration locally

1. **Catalogue check.** Call `command_registry` or MCP
   `tools/list`; assert every command/tool your
   integration uses exists with the capability and
   approval class you expect.
2. **Capability check.** Run your flow against a
   read-only session first; write/export denials must
   surface as structured `capability_denied` errors, not
   crashes.
3. **Format check.** Read `asset_matrix` for your DCC
   format row, plan the import, and check the credits
   manifest (`asset_credits`) records your license and
   attribution correctly.
4. **Compatibility check.** Negotiate ABI versions with
   `web_pack_abi_inspect` and script compatibility with
   the RMScript `script_compatibility` builtin;
   `docs/COMPATIBILITY.md` is the per-release matrix.
5. **Host check.** `rustmotion host check` exercises the
   execution hosts end to end (loopback transport,
   worker loop, journal, bench/golden judges) and prints
   verdicts as JSON for partner CI to consume.

## Boundaries and non-goals

- No bespoke per-partner forks; partners integrate
  through the contracts above or not at all.
- No hosted cloud rendering, multi-tenant service or
  remote worker transport with TLS/auth today; the
  worker surface is loopback-only and says so.
- No partner certification, logo program or support SLA
  is offered; compatibility evidence is the local checks
  above plus CI.
- Breaking changes follow the compatibility matrix and
  deprecation windows, not silent removal; a negotiated
  ABI or script version that no longer overlaps fails
  explicitly so partners can pin or upgrade deliberately.

## Verification

Run the partner-format checks named above in CI before
claiming an integration works; a format listed here is
supported only where its round-trip test is green.
