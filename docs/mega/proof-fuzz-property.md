# Fuzz and property testing (D24, all domains)

Machinery: `crates/rm-core/src/proof_fuzz.rs`
(governance) + `verify_fuzz` (seeded generation/mutation,
RM-1855/1856). Nothing here has run yet: no cargo-fuzz
targets exist, and seeded mutation corpora in unit tests
are the current live state (parser/VM, RM-1131 partial).

## Targets and seed classes

| Target | Domains | Hostile seed classes |
| --- | --- | --- |
| `script-source` | B01/B11/B12, A05 | Unterminated string, infinite loop, unbounded recursion, invalid UTF-8, capability-escape attempts |
| `scene-ron` | G03, C01, D01 | Nesting bomb, overflow counts, traversal ids, duplicate UIDs, cycle parents |
| `gltf-json` | G01/G02, C03 | Accessor count overflow, buffer byteLength overflow, cyclic node children |
| `archive-manifest` | G01/G09, H06 | `../` traversal, absolute paths, reserved names, symlink entries |
| `subtitle-text` | G16, E16 | Bangla conjuncts, BOM, NUL bytes, overlapping cues, RTL marks |
| `plugin-manifest` | H06/H07 | Oversize fields, bad semver, capability overreach |
| `agent-tool-input` | A04/A13 | Prompt-injection payloads in project content, path confinement escapes |
| `web-asset` | F07/F12 | Hash mismatch, oversize payload, wrong MIME, CSP bypass attempts |

## Corpus governance (enforced by `judge_admission`)

- Entry cap 64 KiB, 512 entries per target; oversize
  means minimize first, not raise the cap.
- Mutated inputs join only with a new coverage bucket;
  crashes/regressions always join (subject to caps).
- Dedup by content fingerprint per target.
- Declared-shape caps (`judge_declared_shape`) are
  checked before allocation in parsers: items, bytes,
  nesting depth. A header claiming 2^64 items is refused
  from the header alone.

## Crash flow

1. Triage (`triage_crash`): sanitizer/invariant breaks
   block; reproducible panic/OOM/timeout blocks; one-off
   timeout is environment noise until repeated.
2. Minimize with the deterministic ddmin schedule
   (`minimization_schedule`); the run replays identically.
3. Promote (`judge_promotion`): reproducible +
   minimized ≤ 4 KiB + named signature ⇒ permanent
   regression fixture with a unit test. Unpromoted
   crashes stay in the crash corpus, never dropped.
4. Fix lands with the regression test in the same PR;
   CI fuzz step runs the regression corpus every time,
   mutation fuzzing on a schedule with a time budget.

## Property invariants (register via `PropertyInvariant`)

Seeded generators only; failures replay from the seed.

| Id | Workstream | Statement |
| --- | --- | --- |
| `ron-roundtrip` | G03 | parse(print(project)) == project |
| `edit-undo-hash` | A04/E12 | edit then undo restores the project hash |
| `vm-interpreter-equal` | B11 | VM edits == interpreter edits on generated programs |
| `assemble-refuses-missing` | G08 | assembly refuses any missing chunk, never partial output |
| `migration-golden` | G03 | migrated project frame stats match pre-migration golden |
| `pose-determinism` | D05/D11 | same inputs ⇒ identical pose hash, repeat and parallel |
| `capability-denial` | B12/H06 | denied capability never mutates project state |
| `subtitle-monotonic` | G16 | cue times monotonic, no negative durations after edit |
| `shard-stability` | D25 | shard membership independent of discovery order |

## Remaining

Runner wiring (cargo-fuzz or seeded harness in CI),
corpus directory on disk, coverage-bucket reporting from
the runner, scheduled long fuzz runs, and per-target
parser entry points. Until then D24 is ModelOnly in
`proof_runbook` accounting, however good the seeds look.
