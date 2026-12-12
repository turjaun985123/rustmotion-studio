# 17 — Security & Governance

Scope: constrain local, network, plugin, and agent capabilities so powerful automation cannot silently become unbounded filesystem, network, or execution access.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0801** P0/H — Write a threat model covering project files, assets, fonts, plugins, MCP clients, remote workers, and update channels.
- [ ] **RM-0802** P0/H — Enforce project-root and configured-asset-root sandboxes for all file reads and writes.
- [ ] **RM-0803** P0/H — Canonicalize paths before policy checks and reject symlink escapes and platform-specific path tricks.
- [ ] **RM-0804** P0/H — Validate archive extraction against zip-slip, absolute paths, device files, and excessive entry counts.
- [ ] **RM-0805** P0/M — Add decompression and media parsing limits to prevent asset bombs and unbounded memory use.
- [ ] **RM-0806** P1/H — Add resource quotas for CPU, GPU, memory, disk, subprocesses, and network connections.
- [ ] **RM-0807** P1/H — Replace shell-string subprocess construction with argv-based execution and explicit environment control.
- [ ] **RM-0808** P1/M — Define an allowlist of executable helpers and validate resolved binaries before use.
- [ ] **RM-0809** P1/H — Keep secrets out of project files, command journals, logs, error reports, and render manifests.
- [ ] **RM-0810** P0/H — Require authenticated, scoped access to the MCP control plane and session event stream.
- [ ] **RM-0811** P1/H — Bind local control servers to loopback by default and require explicit opt-in for remote exposure.
- [ ] **RM-0812** P1/H — Add origin validation and DNS-rebinding protections for browser-facing local services.
- [ ] **RM-0813** P1/M — Add capability scopes for read, edit, render, asset import, filesystem write, network, and plugin actions.
- [ ] **RM-0814** P1/H — Require approval for destructive, expensive, external-network, and export actions when policy demands it.
- [ ] **RM-0815** P1/M — Add short-lived tokens and session revocation for MCP and remote-preview clients.
- [ ] **RM-0816** P1/H — Record an append-only audit trail for security-relevant commands, approvals, and artifact access.
- [ ] **RM-0817** P2/M — Add signed release artifacts and checksum verification for editor and worker downloads.
- [ ] **RM-0818** P1/M — Generate an SBOM and dependency inventory for every release.
- [ ] **RM-0819** P1/M — Add dependency vulnerability scanning and a documented response policy.
- [ ] **RM-0820** P2/H — Add build provenance and reproducible-release checks for distributed binaries.
- [ ] **RM-0821** P1/M — Sign update manifests and verify signatures before applying updates.
- [ ] **RM-0822** P2/M — Use mutually authenticated TLS or signed requests for remote render workers where supported.
- [ ] **RM-0823** P1/H — Redact credentials, tokens, local usernames, and sensitive paths from diagnostics by default.
- [ ] **RM-0824** P2/M — Define data-retention and deletion rules for logs, previews, caches, and render artifacts.
- [ ] **RM-0825** P2/H — Isolate plugins in a process or capability sandbox rather than granting unrestricted host access.
- [ ] **RM-0826** P2/M — Sandbox any expression language or scripting surface with CPU, memory, and API limits.
- [ ] **RM-0827** P1/H — Treat project files, subtitles, fonts, and media metadata as untrusted input.
- [ ] **RM-0828** P1/M — Add parser fuzzing and bounds checks for all external file formats.
- [ ] **RM-0829** P1/M — Add a strict Content Security Policy for any webview or browser-based editor surface.
- [ ] **RM-0830** P1/H — Apply least-privilege Tauri capabilities and filesystem scopes instead of broad shell access.
- [ ] **RM-0831** P1/M — Add explicit network egress policy for asset fetching, telemetry, updates, and external providers.
- [ ] **RM-0832** P2/M — Add rate limiting and request-size limits to local and remote APIs.
- [ ] **RM-0833** P2/M — Add denial-of-service protections for deeply nested projects, animations, and render graphs.
- [ ] **RM-0834** P1/M — Detect and report Unicode spoofing in filenames, asset names, and subtitles where relevant.
- [ ] **RM-0835** P1/M — Use secure temporary directories with restrictive permissions and cleanup verification.
- [ ] **RM-0836** P2/M — Add antivirus or content-scanning hooks for shared asset ingestion without making them mandatory.
- [ ] **RM-0837** P1/M — Add clear trust indicators when a project uses scripts, plugins, external data, or remote assets.
- [ ] **RM-0838** P2/M — Add project permission manifests that declare required filesystem, network, and execution capabilities.
- [ ] **RM-0839** P1/M — Add tests for traversal, symlink, archive, argument-injection, and secret-redaction cases.
- [ ] **RM-0840** P2/M — Add a security review checklist for new renderer, plugin, and MCP surfaces.
- [ ] **RM-0841** P1/M — Document how to report vulnerabilities and how advisories are published.
- [ ] **RM-0842** P2/M — Add a policy decision log for approvals, denials, and overrides.
- [ ] **RM-0843** P2/M — Add organization-level policy hooks for allowed providers, render destinations, and asset sources.
- [ ] **RM-0844** P1/M — Separate public demo assets from user content in storage and permission rules.
- [ ] **RM-0845** P2/M — Add encrypted-at-rest options for sensitive render artifacts and project bundles.
- [ ] **RM-0846** P2/M — Add key rotation and revocation procedures for signing and worker credentials.
- [ ] **RM-0847** P1/M — Add secure defaults for telemetry, external integrations, and remote rendering.
- [ ] **RM-0848** P2/M — Add governance documentation for AI-agent actions, human review, and final publication approval.
- [ ] **RM-0849** P2/M — Add periodic security regression runs to the release process.
- [ ] **RM-0850** P0/M — Document the security boundary of every local process, plugin, MCP tool, and remote worker.
