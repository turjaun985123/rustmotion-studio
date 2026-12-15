# The 189-unit discrepancy — audit and ruling brief

Base: main `04c5428`, ledger **9,709/10,000**, remaining
291 ledger units. Enumerated remaining is **480**
(Plan 1/2 blocked-human 64 + external 70 = 134;
A–H blocked-human 304 + external 42 = 346;
`remaining-plan12-wave9.md`, `remaining-pool-wave7.md`,
`final-product-wave.md`). 480 − 189 = **291**. This doc
audits the 189. It changes no count.

## What the 189 is

The 10,000 denominator enumerates Plan 1/2 items
(RM-0001..2000) plus Plan 3 A–H dimension cells
(RM-2001..10000). During Phases C–G (and fix Domain G)
the ledger also added **surface/execution instances** —
a wired command, panel, builtin, host binding — toward
the same 10,000 total, without those instances being
enumerated items or cells. Later waves then counted
enumerated cells/items covering some of the same ground.
The net residue is 189: ledger counted exceeds
enumerated counted by exactly that much
(9,709 vs 10,000 − 480 = 9,520; 9,709 − 9,520 = 189).

## Enumerated gross instance additions (exact, from PROGRAM_STATUS.md)

| Phase | Gross | Exact composition |
| --- | ---: | --- |
| C surface instances | 265 | D04 session commands 53, D07 MCP tools 53, D29 CLI descriptors 53, D06 editor panels 12, D05 RMScript builtins 69, D04/D30 web commands 25 |
| D execution instances | 22 | actuator execution over 16 mutating pack commands, execution hosts 5 (loopback transport, journal file, worker loop, declarative plugin host, subprocess plugin host), panel dispatch 1 (production social-preset delivery) |
| E instances | 7 | binding consumers 5 (coordinator, transport job source, session lease book, delivery encoder execution, grant enforcement), panel dispatch 2 (pipeline retry, plugin enable/disable) |
| F instances | 45 | E+F surface mounting 40 (one mounted `resolveSurface` plan per E+F workstream, D06/D17/D30 jointly), real hosts 5 (FFmpeg finishing encoder adapter, server-config enforcer, journal rebuild + seed, pack-job status overlay, worker CLI arm) |
| G instances | 4 | adoption book finish, journal restore report/claim, real-FFmpeg encode executor, drain signal |
| Fix Domain G instances | 4 | execution instances counted beside 39 G cells + 4 WS16 items (the 4 items are enumerated; the 4 instances are not) |
| **Gross total** | **347** | |

Offsets that reduce gross 347 to net 189:

- Phase G retired the 40 Phase F joint E+F instances
  when the 120 separated D06/D17/D30 cells were counted
  (+80 net in the ledger for +120 enumerated cells):
  −40 against the gap.
- Wave 16/20 heading undercounts: enumerated prior-closed
  in RM-1..2000 is 590, two more than heading sums:
  −2 against the gap.
- Remaining offset 347 − 40 − 2 − 189 = **116** is
  instance/cell overlap absorbed silently as fix and
  adoption waves counted enumerated cells over the same
  surfaces (per-workstream D04/D05/D06/D07/D29/D30 cells
  over Phase C commands/panels/builtins; WS16–20 items
  over Phase E–G bindings). No wave doc enumerates this
  116 unit-by-unit.

`adopt-plan12-wave8.md` states the same residual in a
different grouping — "265 + 22 + 7 + 45 + 80-net + 4,
plus the 2 heading undercounts, partially offset by
instance/cell overlaps". Note its "80-net" is the Phase G
cell/instance netting above, not 80 instances; grouped
that way the unnamed overlap offset is 236 instead of
116. Both groupings land on 189; neither names the
overlap units.

**Honest limit:** a literal name-by-name list of "the
189" does not exist in the source docs and cannot be
reconstructed without inventing an allocation of the
116 (or 236) overlap offset. The table above is the
exact enumerated gross list; 189 is a net residual, not
189 identifiable units. Any future doc claiming a named
189 list should be treated as fabricated unless it also
publishes the overlap allocation and its evidence.

## Arithmetic, both ways

- Ledger as-is: counted 9,709, remaining 291.
- Enumerated: counted 9,520, remaining 480
  (blocked-human 368 = 64 + 304; external 112 = 70 + 42).
- 480 − 189 = 291 ✓; 9,520 + 189 = 9,709 ✓.
- No CI-closable cell is hidden in either number:
  final-product-wave re-audit found none.

## Recommendation: restate in enumerated units

Restate the headline as **9,520/10,000 enumerated,
480 remaining**, and move instances to a separate,
non-denominator line ("347 gross surface/execution
instances wired in Phases C–G + fix-G, 40 retired in
Phase G"). Reasons: (1) the denominator is enumerated,
so only enumerated units can honestly fill it;
(2) planning against "291 remaining" understates the
real blocked/external task list by 189 tasks;
(3) restating loses no work — every instance stays
recorded, just not as a fraction of 10,000.
Effect: headline −189, remaining +189, zero code or
evidence change. The alternative (keep 9,709) is
defensible only with the footnote carried everywhere
the number appears, including any public claim.

## One-page ruling brief (for the user)

- **Question:** headline 9,709 (ledger, incl. 189 net
  instance units) or 9,520 (enumerated items/cells only)?
- **Option A — restate (recommended):** 9,520/10,000,
  480 left, all blocked-human (368) or external (112).
  Instances reported separately. Cleanest public number.
- **Option B — keep:** 9,709/10,000, 291 "ledger units"
  left, but the actual task list is still 480 items;
  every report must carry that footnote or it misleads.
- **Either way:** no work is undone, no cell reopens,
  tag/signing and hardware verdicts are unaffected.
- **Needed from user:** one word — "restate" or "keep".
  Until ruled, reports should give both numbers.
