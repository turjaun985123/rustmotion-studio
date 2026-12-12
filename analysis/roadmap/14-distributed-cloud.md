# 14 — Distributed & Cloud Rendering

Scope: turn chunk planning and manifests into a dependable render service with queueing, leases, retries, accounting, and verifiable artifacts.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0651** P0/H — Define a persistent job model for renders, previews, exports, and analysis tasks with immutable input digests.
- [ ] **RM-0652** P0/H — Add a durable queue with priorities, fairness, visibility timeouts, and dead-letter handling.
- [ ] **RM-0653** P0/H — Add a worker registry with capabilities, versions, health, capacity, and last-seen timestamps.
- [ ] **RM-0654** P0/H — Implement lease-based task assignment so duplicate workers cannot silently commit the same chunk.
- [ ] **RM-0655** P1/H — Add idempotent chunk commits keyed by job, chunk, and output digest.
- [ ] **RM-0656** P1/H — Add bounded retries with exponential backoff and a typed failure taxonomy.
- [ ] **RM-0657** P1/M — Add worker heartbeats and lease renewal with stale-worker reassignment.
- [ ] **RM-0658** P1/H — Add deterministic chunk manifests containing frame ranges, scene digest, render settings, and dependency versions.
- [ ] **RM-0659** P1/H — Verify every returned chunk against expected frame ranges, dimensions, checksums, and manifest metadata.
- [ ] **RM-0660** P1/M — Add resumable jobs that reuse valid completed chunks after interruption.
- [ ] **RM-0661** P1/H — Add local, network-filesystem, and object-storage artifact backends behind one interface.
- [ ] **RM-0662** P2/M — Add S3-compatible storage with multipart upload, retries, and server-side checksum validation.
- [ ] **RM-0663** P2/M — Add content-addressed caching for frames, proxies, thumbnails, and simulation data.
- [ ] **RM-0664** P1/M — Add resource matching for CPU cores, memory, GPU capability, codec support, and software fallback.
- [ ] **RM-0665** P2/H — Add GPU worker pools with device labels, driver versions, and benchmark-derived suitability.
- [ ] **RM-0666** P1/M — Add job priority classes for interactive preview, review, and batch final renders.
- [ ] **RM-0667** P2/M — Add quotas and concurrency limits per user, project, and worker pool.
- [ ] **RM-0668** P1/M — Add cancellation that stops new assignments, revokes leases, and preserves completed artifacts.
- [ ] **RM-0669** P1/M — Add progress events with completed, running, queued, failed, and remaining chunk counts.
- [ ] **RM-0670** P1/M — Add centralized job logs with chunk attribution and bounded retention.
- [ ] **RM-0671** P2/M — Add straggler detection and speculative re-execution for long-tail chunks.
- [ ] **RM-0672** P2/M — Add cost estimation based on worker time, GPU class, storage, and egress.
- [ ] **RM-0673** P2/M — Add budget caps and hard-stop policies before expensive jobs exceed approved spend.
- [ ] **RM-0674** P2/H — Add multi-tenant isolation for jobs, artifacts, logs, and caches.
- [ ] **RM-0675** P1/H — Add secret injection scoped to tasks without storing credentials in manifests or logs.
- [ ] **RM-0676** P1/H — Add execution sandboxing and path allowlists for remote workers.
- [ ] **RM-0677** P1/M — Add network retry policies that distinguish transient transport errors from permanent failures.
- [ ] **RM-0678** P1/M — Add artifact lifecycle rules including retention, archival, and explicit deletion workflows.
- [ ] **RM-0679** P1/M — Add deduplication of identical chunks across jobs using content digests.
- [ ] **RM-0680** P2/H — Add dependency-aware scheduling so scene analysis, simulation, and encoding run in the correct order.
- [ ] **RM-0681** P2/M — Add scheduling windows and maintenance drains for worker pools.
- [ ] **RM-0682** P2/M — Add worker autoscaling hooks driven by queue depth and projected completion time.
- [ ] **RM-0683** P1/M — Add structured observability for queue latency, throughput, retries, and artifact integrity.
- [ ] **RM-0684** P2/M — Add audit events for job creation, approval, cancellation, artifact access, and deletion.
- [ ] **RM-0685** P2/M — Add signed webhooks for job state changes with replay protection.
- [ ] **RM-0686** P1/M — Add a stable HTTP API for job submission, status, cancellation, and artifact lookup.
- [ ] **RM-0687** P1/M — Add CLI commands that exercise the same distributed job API as the editor and MCP server.
- [ ] **RM-0688** P1/H — Add MCP tools for submitting renders, checking status, cancelling jobs, and retrieving verified output links.
- [ ] **RM-0689** P2/H — Add cloud-render deployment recipes for container and managed-worker environments.
- [ ] **RM-0690** P2/M — Add a local multi-process worker mode for development without requiring cloud infrastructure.
- [ ] **RM-0691** P1/M — Add chunk-level performance metrics to improve future scheduling decisions.
- [ ] **RM-0692** P2/M — Add worker draining that finishes current leases and refuses new work.
- [ ] **RM-0693** P1/M — Add job approval gates for external upload, high cost, or restricted project content.
- [ ] **RM-0694** P2/M — Add a distributed test harness with fake workers that inject delays, failures, and corrupt output.
- [ ] **RM-0695** P2/M — Add chaos tests for worker loss, partial uploads, duplicate commits, and network partitions.
- [ ] **RM-0696** P1/M — Add a reconciliation pass that detects missing, corrupt, or orphaned artifacts.
- [ ] **RM-0697** P2/M — Add output assembly verification before announcing a completed render.
- [ ] **RM-0698** P2/M — Add a render dashboard showing jobs, chunks, workers, costs, and integrity status.
- [ ] **RM-0699** P1/M — Add clear operator documentation for recovery, scaling, security, and failure handling.
- [ ] **RM-0700** P0/M — Document exactly-once, at-least-once, and best-effort semantics for every distributed operation.
