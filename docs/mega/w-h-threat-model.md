# Threat model + security boundaries (RM-1873, RM-1894, H01)

Written counterpart of `write_h_security::standing_threats`
and `standing_boundaries`. Status: written, unwired,
unverified, uncounted. This document states assumptions;
it does not claim enforcement where wiring is pending.

## Assets and actors

Project files, RMScript code, imported assets, fonts,
plugins, browser/review surfaces, distributed workers,
the MCP transport, release artifacts and user data.
Actors: the local user (trusted for their own machine),
project/script/plugin authors (untrusted by default),
network peers, and agents (powerful, approval-gated).

## Boundaries

| Boundary | Trusted | Untrusted | Enforcement | Not assumed |
| --- | --- | --- | --- | --- |
| script-sandbox | host session | RMScript | capability grants + budgets | scripts in a project are trusted |
| plugin-api | core session | plugin code | declared/granted/used sets | signed means safe |
| project-ingest | agent context | project text | fencing + origin labels | project text is user instruction |
| mcp-transport | session | tool caller | auth scope + approvals + audit | localhost is trusted |
| web-review | local service | browser/network | origin + CSP + auth | a review link is a capability |
| worker-fleet | coordinator | workers | leases, fencing, digests | worker output is trusted |
| release-channel | user machine | downloads | SBOM + provenance + signature claims | version number is provenance |
| support-bundle | maintainer | diagnostics | redaction + consent | logs are shareable verbatim |

## Threat register (summary)

T01 prompt injection via project text; T02 script code
execution; T03 asset-parser DoS; T04 font-parser flaws;
T05 plugin privilege escalation; T06 web secret leak;
T07 worker data corruption; T08 MCP privilege escalation;
T09 supply-chain tamper; T10 privacy leak via diagnostics;
T11 path escape; T12 script DoS. Each entry in code names
actor, boundary, mitigation, proof and residual risk;
`threat_register_problems` fails if any asset kind is
uncovered or any field is unstated.

## Residual risks, plainly

- Native plugins are not OS-confined today; the sandbox
  is a policy/API gate until a WASM or OS confinement
  runtime is wired and proven.
- Signature verification, TLS termination and key custody
  are external; code models claims and refuses absence.
- Heuristic secret/injection scanners are tripwires, not
  proofs; capability gates and fencing are the boundary.
- Approval fatigue is a human factor no gate removes.
