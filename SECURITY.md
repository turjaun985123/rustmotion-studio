# Security Policy

Promoted from `docs/mega/product-community-governance.md`
(RM-1985) during Phase C integration.

## Supported versions

RustMotion Studio is pre-1.0 (workspace version 0.1.0;
v0.1.0 is the latest tagged release). Security fixes land on
`main` first; only `main` and the latest tagged release are
supported. Older tags do not receive backported fixes —
upgrade to the latest release or build from `main`.

## Reporting a vulnerability

Do **not** open a public issue for a vulnerability.

Report privately to the maintainer: use GitHub private
vulnerability reporting if it is enabled on the repository,
otherwise contact the maintainer directly through their
GitHub profile. Include the affected version or commit, a
reproduction, and the impact you observed.

Expect an acknowledgement, a fix or mitigation plan, and
credit in the changelog unless you prefer anonymity. Please
allow a reasonable window before public disclosure; actively
exploited issues jump the queue.

## Scope

In scope: the CLI, the MCP/session control plane (workspace
escape, capability bypass), the plugin sandbox and host,
template/project parsers (untrusted RON/glTF and other asset
formats), RMScript sandboxing, and the web runtime bridge.
Parser panics on untrusted input are security-relevant:
typed errors are the contract, and a panic reachable from a
crafted project or asset file is a bug worth reporting
privately if it can be triggered remotely or by opening an
untrusted file.

## Dependency vulnerability scanning and response (RM-0819)

### Scanning (pre-existing, verified)

Dependency vulnerability scanning already runs in CI; this
section documents the response policy around it.

- Every CI run executes `cargo audit` against the workspace
  `Cargo.lock` and `cargo audit --file
  editor/src-tauri/Cargo.lock` against the Tauri shell's
  separate lockfile (`.github/workflows/ci.yml`, "Dependency
  vulnerability audit" step, using `taiki-e/install-action`
  to install `cargo-audit`). A known vulnerability in either
  lockfile fails the build — it is a gate, not a report.
- Dependabot watches all four ecosystems weekly
  (`.github/dependabot.yml`): Cargo (workspace), Cargo
  (`editor/src-tauri`), npm (`editor`), and GitHub Actions.
  Dependabot PRs are the routine update path; `cargo audit`
  is the enforcement path when an advisory lands between
  updates.
- Audit configuration lives in `.cargo/audit.toml`. It
  carries no ignored advisories by default; see the
  exception process below for the only way an entry gets
  added.

`cargo audit` checks RustSec advisories. It does not cover
npm packages, GitHub Actions, or system libraries (FFmpeg,
WebKitGTK, Mesa) — those are covered by Dependabot (npm,
Actions) and by the host OS respectively, and a critical
advisory in any of them follows the same response policy.

### Triage

When the audit gate goes red or an advisory is reported:

1. **Confirm.** Reproduce locally with the same two
   `cargo audit` commands CI runs. Record the advisory ID
   (RUSTSEC-YYYY-NNNN), the affected crate and version, and
   the fixed version if one exists.
2. **Reachability.** Determine whether the vulnerable code
   is reachable in this project: is the crate in the shipped
   CLI/editor dependency graph (vs. dev-only), and is the
   affected function/feature actually exercised (parsers of
   untrusted RON/glTF/assets, network-facing MCP/HTTP,
   plugin host, and archive handling are the high-exposure
   surfaces named in Scope above)? "Not reachable" requires
   evidence — the feature flags in `Cargo.toml`, the call
   graph, or a test — not an assumption.
3. **Severity.** Use the RustSec/CVSS severity, adjusted by
   reachability: a critical advisory in unreachable code is
   handled as medium; a medium advisory in an untrusted-input
   parser is handled as high.

### Response SLA

Targets from the moment the advisory is confirmed, for the
supported lines (`main` + latest release). This is a
single-maintainer pre-1.0 project; the targets are
commitments to act, and missing one is reported in the
issue/PR rather than silently slipped.

| Severity (reachability-adjusted) | Acknowledge / triage | Fix or mitigation merged |
| --- | --- | --- |
| Critical | 1 business day | 7 days |
| High | 2 business days | 14 days |
| Medium | 5 business days | 30 days |
| Low | Next triage pass | Next release, at most 90 days |

"Fix or mitigation" means one of, in preference order:
upgrade to a fixed version; replace/remove the dependency;
disable the affected feature; or a documented workaround
that removes reachability. The fix lands with the lockfile
update in the same commit, and CI must show the audit gate
green on that exact commit before the advisory is called
resolved. If a fixed version does not exist yet, the
mitigation path and the upstream tracking issue are recorded
in the repository issue for the advisory, and the SLA clock
keeps running.

### Exceptions (ignored advisories)

An advisory may be ignored in `.cargo/audit.toml` only when
all of the following hold:

- Reachability analysis (step 2 above) shows the vulnerable
  code cannot be exercised in the shipped artifacts, **or**
  no fixed version exists and a mitigation removes
  reachability;
- The ignore entry is added in a PR that links the advisory,
  states the reachability evidence, and names an expiry date
  at most 90 days out;
- A tracking issue stays open until the entry is removed.

Critical, reachable advisories are never ignored — the build
stays red until fixed or mitigated. Expired exceptions are
re-triaged from scratch: re-prove unreachability and renew
once, or fix. An ignore entry without a linked issue and
expiry is removed on sight in review.

### Disclosure

Dependency fixes are described in the changelog by advisory
ID once the fix is merged (the advisory itself is already
public via RustSec). Vulnerabilities in RustMotion's own
code follow the private reporting flow above; a dependency
advisory that also exposes a RustMotion-specific reachable
path is treated as both: fix the dependency on the SLA
above, and coordinate any RustMotion-specific detail
privately until the fix ships.
