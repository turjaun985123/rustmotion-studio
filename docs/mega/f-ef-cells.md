# Phase F writer 3 — E+F remaining dims + surface wiring

Branch `mega/f-ef` off main `38dd7bb`. New files only; no
local builds/tests (CI is judge). Status: **code-exists,
unverified** until integrator wiring + CI green.

## Files

| File | Covers |
| --- | --- |
| `docs/mega/f-ef-evidence.md` | 40 WS x 42 remaining dims, concrete per WS, blocker per unclaimed cell |
| `editor/src/evidence2EfCatalog.ts` + test | Same grid as typed data; D03 cell math, D09 audit, D11 hash, claimed sets |
| `editor/src/evidence2EfSurface.ts` + test | D06/D17/D30 wiring: mount/readonly/blocked, ARIA EN/BN, focus, RTL, reduced motion, EF2_* taxonomy |
| `crates/rm-web/src/evidence2_ef_catalog.rs` | Rust mirror (integrator adds `pub mod`) |
| `crates/rm-web/src/evidence2_ef_surface.rs` | Rust mirror of wiring logic |
| `docs/mega/f-ef-cells.md` | This map |

## Claimed honest (pending mounting + CI, 0 closed here)

- Remaining dims: 1,680 described, **200 claimed**
  (D03 identity, D09 validation, D10 taxonomy, D11
  determinism, D21 unit tests — x40; this code is the
  proof), 1,480 not claimed with named blockers (measured
  D12, goldens D23, hardware/device, host execution,
  release/acceptance/proof artifacts, etc.).
- Surface wiring D06/D17/D30: **120 claimed pending
  mounting**. Phase E counted these zero; this slice adds
  executable `resolveSurface` logic (session/embed/XR/tier
  gates, ARIA role + BN label, RTL mirroring with logical
  focus order, reduced motion, fallback text, typed codes)
  but App.tsx/panels mounting is integrator work outside
  new-files scope, and screen-reader/real-display verdicts
  are the user's. Integrator may downgrade to instances
  actually mounted, as Phase E did for panels.
- No double count: Phase E dims D01/D02/D26/D27/D50 are
  excluded from the remaining grid (audit-enforced union
  = 50 disjoint); D06/D17/D30 were counted zero in Phase E.

## Integrator wiring

1. `crates/rm-web/src/lib.rs`: `pub mod evidence2_ef_catalog; pub mod evidence2_ef_surface;`
2. Mount `resolveSurface`/`resolveWorkspace` in App/panels
   (dock plan, aria props, dir/rtlMirrored, fallback render).
3. CI green (vitest + Rust), then ledger promotion only
   for claimed cells actually wired; user verdicts for
   display/screen-reader/mobile/XR/WebGPU pixels.
