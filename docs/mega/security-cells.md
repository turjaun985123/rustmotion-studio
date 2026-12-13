# Mega write-all — Verification / Security slice

Phase A (write-all first, fix later). Branch `mega/security` off
`mega-write-all`. **Status of everything below: code exists as
new, self-contained modules with `#[cfg(test)]` tests; nothing
is wired into `lib.rs` dispatch, the VM, the transports or CI
yet, and no item is claimed closed.** Integration, CI proof and
ledger counting belong to the fix phase. Dependencies used:
only existing `serde` / `serde_json` / `sha2` + std.

Files:

- `crates/rm-session/src/security_capability.rs` — capability
  grants, sandbox default, permission manifests, approval gates
- `crates/rm-session/src/security_audit.rs` — hash-chained
  append-only audit trail model
- `crates/rm-session/src/security_redact.rs` — secret scanning,
  text/path/JSON redaction
- `crates/rm-session/src/security_paths.rs` — path
  normalization, allowlists, archive + temp-dir safety
- `crates/rm-session/src/security_limits.rs` — rate limits,
  size limits, script budgets, traversal budgets
- `crates/rm-session/src/security_auth.rs` — token auth/scopes,
  origin/TLS/CSP/desktop-scope policy
- `crates/rm-session/src/security_injection.rs` — untrusted
  content classification, stripping, fencing
- `crates/rm-core/src/verify_taxonomy.rs` — cross-domain error
  taxonomy
- `crates/rm-core/src/verify_determinism.rs` — frame hashes,
  tolerances, determinism matrix
- `crates/rm-core/src/verify_fuzz.rs` — seeded corpus/mutation,
  property harness, shrinker
- `crates/rm-core/src/verify_provenance.rs` — SBOM, provenance,
  signature claims, evidence bundle, update entries
- `crates/rm-core/src/verify_preflight.rs` — preflight, compat
  matrix, release gates, support bundle, verification ledger

## Plan 2 WS18 (RM-1851..1900) → evidence

Legend: **code** = pure logic + tests exist in this slice;
**partial** = model/contract only, producer/enforcement
elsewhere; **blocked** = needs work outside this slice.

| Item | State | Evidence / gap |
| --- | --- | --- |
| RM-1851 error taxonomy | code | `verify_taxonomy::TAXONOMY` (scene/script/rig/render/web/production/security), validation, legacy-code mapping (partial mapping table) |
| RM-1852 golden 3D scenes | partial | comparison contract in `verify_determinism`; the golden scenes/renders themselves are renderer/CI work — blocked here |
| RM-1853 frame hashes + tolerances | code | `frame_hash`, `compare_frames`, `FrameTolerance` |
| RM-1854 determinism matrix | code (model) | `MatrixCell`, `summarize_matrix` (unmeasured blocks claim); measured cells need CI/hardware runs — blocked |
| RM-1855 script fuzzing | partial | corpus/mutation/property harness in `verify_fuzz`; running it against parser/VM is fix-phase/CI |
| RM-1856 asset parser fuzzing | partial | seed corpora for glTF/archive/scene/subtitle; parser runs blocked as above |
| RM-1857 rig tests | blocked | rig domain tests belong to the rig slice; only taxonomy/preflight hooks here |
| RM-1858 animation tests | blocked | animation slice |
| RM-1859 physics fixtures | blocked | simulation slice |
| RM-1860 web runtime tests | blocked | web slice / browser proof |
| RM-1861 MCP contract tests | partial | auth/approval/audit models to test against; contract test suite is fix-phase |
| RM-1862 agent-skill evals | blocked | needs eval harness + realistic tasks |
| RM-1863 sandbox by default | code (policy) | `GrantSet::sandbox_default`; VM enforcement wiring is fix-phase |
| RM-1864 capability grants | code | `Capability`, `Grant`, `GrantSet::check`, attenuation |
| RM-1865 path canonicalization/allowlists/symlink denial | code | `security_paths::{normalize_relative,is_within_allowlist,check_resolved_within}`; pairing with real `canonicalize` is fix-phase |
| RM-1866 script limits | code (accounting) | `ScriptBudget`/`BudgetMeter`; VM charging hooks fix-phase |
| RM-1867 plugin isolation boundary | code (policy) | attenuation rule in `security_capability`; process/WASM isolation itself is plugin slice — blocked |
| RM-1868 secrets out of artifacts | code | `security_redact::{scan_text,redact_json,assert_secret_free}`; call-site wiring fix-phase |
| RM-1869 append-only audit trail | code (model) | hash-chained `AuditTrail`; file backing over existing JSONL fix-phase |
| RM-1870 dependency scan + SBOM | partial | SBOM model/validation/license flags; generating from Cargo.lock + vuln DB lookup blocked (no network/DB in slice) |
| RM-1871 sign releases/updates | partial | `SignatureClaim`, `UpdateEntry`; real signing keys + crypto verification blocked — explicitly not faked |
| RM-1872 provenance + reproducible checks | code (model) | `Provenance`, `check_reproducible`; CI double-build proof fix-phase |
| RM-1873 threat model | partial | inputs/boundaries encoded in `security_injection` + this doc; the full written threat-model document is still owed |
| RM-1874 untrusted prompt-injection content | code | origin labels, invisible-char stripping, heuristic signals, fencing |
| RM-1875 decompression/media/node/script limits | code | `SizeLimits` checks |
| RM-1876 DoS protections | code (budgets) | `TraversalBudget`, `RateLimiter` actor cap, size limits; enforcement wiring fix-phase |
| RM-1877 rate + request-size limits | code | `TokenBucket`, `RateLimiter`, `check_request` |
| RM-1878 authenticate + scope MCP/web-review | code (policy) | hashed-token `authenticate`, `AccessScope`; transport wiring fix-phase |
| RM-1879 TLS + origin validation | partial | `origin_allowed`, `check_transport` policy; TLS termination itself blocked (transport) |
| RM-1880 CSP + secure webview defaults | code (policy) | `CspPolicy` builder + auditor; header emission in editor/web fix-phase |
| RM-1881 least-privilege desktop | code (policy) | `DesktopScope::least_privilege` + widening report; Tauri config wiring fix-phase |
| RM-1882 archive extraction safety | code | `validate_archive` (traversal/bomb/link/device/dupes) |
| RM-1883 parser hardening | partial | `declared_fits` overflow guard + fuzz seeds; per-parser adoption fix-phase |
| RM-1884 secure temp dirs + cleanup | code | `temp_dir_name`, `check_cleanup_target` |
| RM-1885 redact diagnostics | code | `redact_text`, `redact_path`, `redact_json` |
| RM-1886 permission manifests | code | `PermissionManifest::validate/partition` (request ≠ grant) |
| RM-1887 approval gates | code | `ActionClass`, args-bound `ApprovalRequest::authorize`, no self-approval |
| RM-1888 incident response procedures | blocked | process/runbook document, not code; owed as docs |
| RM-1889 security regression tests | code (cases) | path/archive/secret/injection cases in module tests; CI execution fix-phase |
| RM-1890 fuzz/security in release pipeline | partial | `ReleaseGate::Security` + harness; CI workflow changes are outside disjoint-file scope — blocked here |
| RM-1891 compatibility matrix | code (model) | `CompatRow`, unknown-version rejection; populated matrix data fix-phase |
| RM-1892 release gates | code (model) | `evaluate_release` (unmeasured blocks); CI wiring blocked as RM-1890 |
| RM-1893 support bundles | code (model) | `SupportBundle::shareable`; bundle assembly fix-phase |
| RM-1894 document boundaries/assumptions | partial | module docs state boundaries; consolidated security-boundary doc still owed |
| RM-1895 disclosure policy | blocked | policy document (SECURITY.md), owed |
| RM-1896 untrusted-project acceptance scenario | partial | primitives exist (manifest partition, fencing, preflight); end-to-end scenario test fix-phase |
| RM-1897 render preflight | code (aggregation) | `evaluate_preflight`, blocker ids cannot be downgraded; check producers fix-phase |
| RM-1898 human approval of final assets | code (policy) | `FinalDelivery`/`Paid` named-human + no self-approval |
| RM-1899 release evidence bundle | code (model) | `validate_evidence_bundle`; bundle production fix-phase |
| RM-1900 verified/hardware/unknown ledger | code (model) | `VerificationClaim` (no evidence ⇒ Unknown), matrix unmeasured state; populated ledger fix-phase |

## Plan 3 domain H cells mapped to this slice

Cells are workstream × dimension (`analysis/plan-3/00-dimensions.md`).
Only cells this slice's code actually addresses are listed;
the rest of domain H (docs, templates, marketplace, community,
licensing, training, metrics, research) is other slices.

| Cells | Evidence |
| --- | --- |
| H01 Security architecture × D02/D09/D10/D14/D15/D24/D38/D44 | capability/audit/redact/paths/limits/auth/injection modules; taxonomy; preflight |
| H02 Supply chain × D15/D24/D47/D49 | `verify_provenance` SBOM/provenance/evidence; fuzz harness |
| H03 Release engineering × D20/D47/D49 | release gates, evidence bundle, update entries, reproducibility verdicts |
| H06 Plugin SDK × D14/D41 | capability attenuation boundary (policy half only) |
| H10 Support & operations × D37/D44 | rate/cost budgets, support-bundle redaction gate |
| H13 Compatibility matrix × D20/D45 | compat rows + unknown-version rejection |
| H17 Data privacy × D14/D44 | redaction, auth scopes, untrusted-content handling |
| H18 Incident response × D15 | hash-chained audit trail (detection evidence); procedures blocked (RM-1888) |
| H12 Benchmarking × D11/D23 | determinism matrix/tolerance contract (measurements blocked) |

## Honest blocked / not-done list

1. **No wiring**: modules are not declared in either `lib.rs`
   (disjoint-files rule); nothing enforces these policies at
   runtime yet, and tests have not run in CI.
2. **No real cryptography beyond SHA-256 hashing**: signature
   verification, TLS, key storage need release/transport
   infrastructure and key custody decisions.
3. **No measured evidence**: determinism matrix cells, fuzz
   runs, golden scenes, double-build reproducibility and the
   untrusted-project scenario all need CI/hardware execution.
4. **Domain test suites** (rig/animation/physics/web, RM-1857..
   1860) and agent-skill evals (RM-1862) belong to their
   slices.
5. **Policy documents owed**: threat model (RM-1873),
   incident response (RM-1888), boundary doc (RM-1894),
   disclosure policy (RM-1895).
6. **Heuristics are tripwires, not proofs**: secret scanning
   and injection signals over/under-match by design; the
   capability gates and fencing are the actual boundary.
7. **CI/release-pipeline changes** (RM-1890/1892 wiring) are
   outside this slice's disjoint file set.
