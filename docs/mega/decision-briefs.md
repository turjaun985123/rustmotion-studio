# Decision briefs — conditional classes and the D50 owner

Base: main `04c5428`, ledger 9,709/10,000 (9,520
enumerated; see `discrepancy-189-audit.md`). Every class
below is already counted in 9,709 and rides on an
adjudication a stricter reading would reverse. This doc
changes no count; it prices each ruling.

## Roman Bangla summary (age porun)

- **D50 owner (155 cell):** ekhon owner holo ekta ROLE
  (sole maintainer), kono named person na. Apni jodi
  ekta naam den (nijer naam-i hobe), 155 cell pakka
  hoye jabe, count ek-i thakbe 9,709. Naam na dile ar
  named-person niyom manle count hobe 9,554.
- **D30 web (120) + D31 native (40):** headless Chrome /
  native re-execution diye count kora. Strict niyom
  manle 160 cell baad, count 9,549.
- **D46 deprecation (flagged 68) + D49 proof (flagged
  38):** alias warning ar unsigned proof bundle diye
  count. Strict manle aro 106 baad.
- **Wave 9 surface (185) + Wave 8 source-verified
  (246):** module-e execute / source check kore count,
  live product surface-e mount kora na (surface) ba
  spawn kore chalano na (source). Strict manle 431 baad.
- **Sob strict ekshathe manle:** 9,709 − 852 = 8,857.
  Kono kaj noshto hobe na, shudhu count-er niyom
  bodlabe. Apnar siddhanto: kon kon class thakbe,
  kon kon baad — ar D50-r jonno ekta naam.

## English detail

### 1. D50 ownership — 155 cells (Wave 6)

Counted as named **role** owner (sole maintainer) +
support path + escalation + executed runbook drill per
workstream (`adopt-d50-wave6.md`; A–F x20, G x18, H x17;
5 prior-counted). Fix-audit precedent required a named
**person**.
- **Name needed:** one name for the sole-maintainer role
  closes the whole tranche — no per-workstream names, no
  fake person. The name goes in the owner table/runbooks.
- Role-owner ruling stands, or name supplied: **9,709**
  (no change; name makes it unconditional).
- Named-person precedent held, no name: 155 → zero,
  **9,554** ledger (9,365 enumerated), remaining +155.
- Recommendation: supply the name; cheapest 155 cells
  in the program to make unconditional.

### 2. D30 web surface — 120 cells (Wave 6 A/B 40 + Wave 7 C/D/G/H 80)

Counted on the headless-Chrome shape: CI `web-wasm` job
+ `scripts/web-proof.mjs` asserted, bound per workstream
to its subject digest. Chrome executes the web-showcase
player, not each workstream surface in a browser.
- Shape accepted: 9,709. Stricter reading (each surface
  executed in-browser): −120 → **9,589**. The Wave 7 80
  fall with the Wave 6 40; they cannot be split honestly.

### 3. D31 native runtime — 40 cells (Wave 7 C/H)

Counted on native subject re-execution, digest-equal
(D x20 Wave 3, E/G x20 Wave 4 precedent). C/H were zeroed
in fix audits under a stricter renderer-adoption /
real-display reading; display verdict remains the user's.
- Precedent accepted: 9,709. Stricter reading: −40 →
  **9,669**. F D31 x4 stays zero either way.

### 4. D46 deprecation — flagged 68 cells

Two flagged legs: Wave 6 G/H 34 (`preview_cancel` alias
re-claimed per workstream, reversing Wave 4/5 G/H
adjudication) and Wave 8 shared B16/F18 34 (new product
deprecations: RMScript `state()` → `project_state()`,
JS `state()` → `getState()`; final wave made them live).
Earlier alias legs (A19, C/D 40, E20 class) were counted
without the reversal flag.
- Both legs accepted: 9,709. Wave 6 leg rejected: −34 →
  9,675. Wave 8 product decision rejected: −34 → 9,675
  (legs independent). Both rejected: −68 → **9,641**.
- Note: rejecting Wave 8 now also means un-shipping a
  live deprecation warning, not just uncounting cells.

### 5. D49 proof artifact — flagged 38 cells (Wave 5 E/F)

Counted as unsigned SHA-256 proof bundles, tamper/forgery
refused (G/H Wave 4 shape: G17 + H19). F Wave 4 zeroed
D49 because bundles are not signed/archived from a green
run; Wave 5 E/F 38 is flagged against that stricter
reading.
- G/H precedent accepted: 9,709. Stricter F reading for
  the flagged leg: −38 → **9,671**. Applied uniformly to
  every unsigned-bundle leg (E/F 38 + G17 + H19 = 74):
  −74 → 9,635. Signing bundles with a local key +
  archiving from CI would make the class unconditional
  without a ruling — coordinator option.

### 6. Wave 9 surface class — 185 items (Plan 1/2)

Real generators/executors run in-module on real subjects;
user-visible mounting (CLI verbs 38, editor panels/store
54, RMScript features 35, docs/skill/web wrappers) is
shared wiring named in `adopt-plan12-wave9.md`. Engine
class 569 stands separately.
- Module execution accepted: 9,709. Surface trimmed
  wholesale: −185 → **9,524**. Mounting the surfaces in
  shared files (coordinator wiring list exists) removes
  the condition without a count change.

### 7. Wave 8 source-verified class — 246 items (Plan 1/2)

Of Wave 8's 484 firm items, 238 are dispatch-executed
and **246 are source-verified** (`S:<path>:<needle>`
assertions over shipped CLI/editor/doc/CI source; counted
from the grouped proof table in `adopt-plan12-wave8.md`).
CLI binary/editor UI are not spawned from rm-session.
Also flagged separately: 17 new-engine items (public
rm-session API, no dispatch wiring).
- Source verification accepted: 9,709. Trimmed as a
  class: −246 → **9,463**. New-engine also trimmed:
  −17 more → 9,446.

## Combined effect

Classes are disjoint (D50/D30/D31/D46/D49 are A–H cells;
Wave 8/9 classes are Plan 1/2 items), so effects add:
155 + 120 + 40 + 68 + 38 + 185 + 246 = **852**.
All-strict floor: 9,709 − 852 = **8,857** ledger
(8,668 enumerated). No ruling here deletes code or
evidence; each only moves counted ↔ remaining. The
reverse also holds: naming the D50 owner, mounting
Wave 9 surfaces, and signing D49 bundles convert
conditional counts to unconditional at zero count cost.

## Rulings needed, in order of leverage

1. D50 owner name (155 made unconditional, one word).
2. Wave 8 source-verified class (246 at stake).
3. Wave 9 surface class (185; or order the mounting).
4. D30 shape (120), D46 legs (34 + 34), D31 (40),
   D49 signed-vs-unsigned (38 flagged, 74 uniform).
