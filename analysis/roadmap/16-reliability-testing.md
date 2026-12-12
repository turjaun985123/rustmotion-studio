# 16 — Reliability & Testing

Scope: make correctness verifiable without relying on a developer watching the app, and make failures reproducible across CLI, editor, and distributed workers.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0751** P0/H — Define a stable error taxonomy with codes, user messages, causes, and retryability metadata.
- [ ] **RM-0752** P0/H — Standardize `Result` and error-context conventions across all crates and public APIs.
- [ ] **RM-0753** P0/H — Build a headless integration harness that exercises project load, evaluation, render, audio, and export without a display.
- [ ] **RM-0754** P0/H — Add golden-image tests for representative scenes with explicit tolerances and review metadata.
- [ ] **RM-0755** P1/M — Add audio hash and loudness tests with documented sample-rate and platform tolerances.
- [ ] **RM-0756** P0/M — Add determinism tests that render the same project twice and compare manifests and outputs.
- [ ] **RM-0757** P1/M — Add a CI matrix for supported operating systems, Rust versions, and software-render fallbacks.
- [ ] **RM-0758** P2/M — Add optional hardware-GPU CI lanes when runners with stable drivers are available.
- [ ] **RM-0759** P1/M — Add property-based tests for project parsing, migrations, animation curves, and byte hashing.
- [ ] **RM-0760** P1/H — Add fuzz targets for project JSON, asset importers, subtitle parsers, and archive handling.
- [ ] **RM-0761** P2/M — Add long-running soak tests for editor sessions, preview loops, and worker processes.
- [ ] **RM-0762** P1/H — Add crash-recovery tests that simulate interrupted writes and restore from snapshots.
- [ ] **RM-0763** P1/M — Add migration tests for every published project schema version.
- [ ] **RM-0764** P2/M — Add distributed chaos tests for worker loss, duplicate leases, partial uploads, and corrupt chunks.
- [ ] **RM-0765** P1/M — Add a curated fixture library with licenses, expected outputs, and usage notes.
- [ ] **RM-0766** P1/M — Add a software-render reference profile so tests remain runnable without a real GPU.
- [ ] **RM-0767** P2/M — Add mocked GPU and storage backends for deterministic failure injection.
- [ ] **RM-0768** P1/M — Add injectable clocks and time sources for animation, autosave, leases, and retries.
- [ ] **RM-0769** P1/M — Add assertions for public API invariants rather than relying only on UI-level tests.
- [ ] **RM-0770** P2/M — Add snapshot review tooling with approve/reject metadata kept outside source fixtures.
- [ ] **RM-0771** P1/M — Add a flaky-test policy that quarantines nondeterministic tests with an owner and deadline.
- [ ] **RM-0772** P1/M — Add structured logs with request, job, session, and entity correlation IDs.
- [ ] **RM-0773** P2/M — Add optional tracing spans around expensive operations with bounded retention.
- [ ] **RM-0774** P1/M — Add panic handling that preserves actionable context and avoids corrupting project files.
- [ ] **RM-0775** P2/M — Add breadcrumb capture for the last commands, warnings, and resource events before a failure.
- [ ] **RM-0776** P1/M — Add a support-bundle command containing logs, versions, profiles, and redacted diagnostics.
- [ ] **RM-0777** P1/M — Add a reproducible-command generator for failures originating from the editor or MCP.
- [ ] **RM-0778** P2/M — Add a compatibility matrix for project formats, renderer features, codecs, and platforms.
- [ ] **RM-0779** P1/M — Add release smoke tests covering install, project open, preview, render, and export.
- [ ] **RM-0780** P1/M — Add API contract tests for CLI output, session events, and MCP tool schemas.
- [ ] **RM-0781** P1/M — Add schema compatibility tests that reject unknown-breaking changes and preserve unknown fields.
- [ ] **RM-0782** P2/M — Add canary and rollback procedures for editor and render-worker releases.
- [ ] **RM-0783** P1/M — Add dependency pinning and reproducible lockfile policy for release builds.
- [ ] **RM-0784** P2/M — Add security regression tests for path traversal, archive bombs, and unsafe subprocess arguments.
- [ ] **RM-0785** P2/M — Add performance regression tests that track meaningful budgets rather than absolute timings.
- [ ] **RM-0786** P1/M — Add test coverage for cancellation at every long-running boundary.
- [ ] **RM-0787** P2/M — Add failure-injection tests for disk-full, permission-denied, and read-only filesystem conditions.
- [ ] **RM-0788** P1/M — Add validation tests for unsupported codecs, malformed media, and missing fonts.
- [ ] **RM-0789** P2/M — Add renderer comparison tests across CPU and GPU paths with documented differences.
- [ ] **RM-0790** P1/M — Add project validation tests for duplicate IDs, cycles, missing references, and invalid ranges.
- [ ] **RM-0791** P2/M — Add a deterministic random test mode for procedural effects and simulation.
- [ ] **RM-0792** P1/M — Add regression tests for the live session command bus and concurrent command ordering.
- [ ] **RM-0793** P2/M — Add tests for editor reconnection, stale state, and conflicting agent actions.
- [ ] **RM-0794** P1/M — Add a release checklist that distinguishes verified facts from unverified claims.
- [ ] **RM-0795** P2/M — Add observability for feature-flag changes and rollout state.
- [ ] **RM-0796** P1/M — Add a bug-report template that requests the minimal reproducible project and command journal.
- [ ] **RM-0797** P2/M — Add automated issue labeling based on error codes and subsystem ownership.
- [ ] **RM-0798** P1/M — Add documentation tests for command examples and MCP schemas where feasible.
- [ ] **RM-0799** P2/M — Add a reliability scorecard covering crash rate, render success, corruption, and recovery time.
- [ ] **RM-0800** P0/M — Document what is tested in CI, what requires real hardware, and what remains unverified.
