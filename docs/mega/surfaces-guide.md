# Dimension surfaces — how to use the descriptor contracts

Companion to `surfaces-cells.md` (the 1,600-cell map). This guide
is the D26-style task guide for the pack itself: what each
descriptor means, how a workstream satisfies its ten surface
cells, and how Phase B promotes cells without overclaiming.

## The one-paragraph model

Every Plan 3 workstream (A01…H20) owes the same ten surfaces:
a typed session command (D04), an RMScript API (D05), an editor
surface (D06), an MCP tool (D07), import/export (D08), docs
(D26), a tutorial (D27), a template (D28), a CLI surface (D29),
and a web surface (D30). The `surface_*` modules define one
descriptor type per dimension, a validator that returns *every*
contract violation in stable order, and an honest floor
descriptor generated from the workstream slug. A cell is
`model_only` until the descriptor is cross-checked against the
live surface (`wired`), CI proves the wiring (`ci_verified`),
and the ledger records it (`closed`).

## Naming conventions (derived, never invented per surface)

For workstream slug `materials_pbr` (C04):

| Surface | Floor name |
| --- | --- |
| D04 commands | `materials_pbr_inspect`, `materials_pbr_apply` |
| D07 MCP tools | identical to D04 (1:1 mirror, rm-mcp contract) |
| D05 RMScript | module `studio.materials_pbr`, fns `inspect`/`apply` |
| D06 editor | inspector section dispatching the D04 pair |
| D29 CLI | `materials-pbr inspect`, `materials-pbr apply` |
| D26 docs | `docs/reference/materials_pbr.md`, `docs/guides/materials_pbr.md` |
| D27 tutorial | "First steps with Materials and PBR" (inspect→apply→verify) |
| D28 template | `materials_pbr_starter` (title/duration_frames/aspect) |
| D30 web | probe `web_capabilities`, prefers WebGPU, minimum WebGL2 |

Real surfaces with better names already in the repo win; the
floor exists so no workstream silently owes nothing.

## Invariants the validators enforce (and why)

- **Journal partition (D04).** Every command is journaled or
  carries exactly one exclusion reason; a mutating command may
  not claim the `read_only` exclusion — that would silently
  break crash recovery (`journal.rs`).
- **Undo honesty (D04/D06).** Mutations declare undo behavior;
  irreversible ones need an approval class plus a required
  confirm argument, and the editor surface states its undo hint.
- **No UI-only mutations (D06, RM-1600).** Every mutating
  affordance names the session command it dispatches.
- **Capability ceiling (D05).** A script function that touches
  scene state names the session command it lowers to; pure
  functions lower to nothing; examples may not contain host
  access (`std::fs`, `exec(`, URLs, …).
- **MCP fidelity (D07).** Tool name, approval, and hints mirror
  the command; `openWorldHint` is forced false (tools are
  workspace-confined); `session_id` is transport-injected and
  may not be declared as a command argument.
- **Loss honesty (D08).** `lossless` rows list no losses and
  round-trip identically; subset/typed-unsupported rows must
  name their losses, and the descriptor names where the loss
  report reaches the user.
- **Scriptability (D29).** `--json` always; `--dry-run` when
  mutating; exit codes documented including a failure code.
- **Tier honesty (D30).** Minimum ≤ preferred tier, a fallback
  message below minimum, and no claiming WebGPU proof that does
  not exist yet.
- **Docs honesty (D26/D27/D28).** Limitations section and
  runnable examples are mandatory; tutorials run real commands
  and state a checkable outcome; template defaults must pass
  their own variable checks, and unknown instantiation
  variables are rejected.

## Limitations

- Descriptors are contracts, not implementations. Nothing here
  adds a command, tool, panel, subcommand, page, or template.
- Floor descriptors are deliberately minimal (inspect/apply).
  Workstreams whose real surface is richer — most of them —
  must replace the floor in Phase B; keeping the floor where a
  real surface exists would understate, and counting the floor
  as the surface would overstate. Both are Phase B review items.
- Example/tutorial checks are textual and structural; only
  executing them against the wired system (Phase B) proves
  they run.
- The matrix digest is FNV-1a change detection, not a security
  hash or proof artifact.

## Phase B promotion recipe (per cell)

1. Wire the module; CI green on that commit.
2. Cross-check the descriptor against the live surface
   (registry names, MCP tool list, editor panels, clap tree,
   web probe, files on disk); record the check as evidence and
   promote to `wired`.
3. CI green on the wiring commit → `ci_verified` with the run
   as evidence.
4. Ledger entry → `closed`. `not_applicable` only from
   `model_only`, only with a stated reason, and it is terminal.
