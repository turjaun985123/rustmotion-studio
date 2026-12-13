# Security Policy

Promoted from `docs/mega/product-community-governance.md`
(RM-1985) during Phase C integration.

## Supported versions

RustMotion Studio is pre-1.0 (workspace version 0.1.0, no
tagged release yet). Security fixes land on `main`; only the
current `main` is supported. When tagged releases begin, this
section will name the supported release lines.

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
