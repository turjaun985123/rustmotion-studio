//! Domain G remaining-cell catalog (rm-distributed slice).
//!
//! Plan 3 domain G is RM-8001..9000: 20 workstreams x 50
//! dimensions (`analysis/plan-3/07-production-cloud.md`,
//! `00-dimensions.md`). Prior slices claimed 193 cells
//! code-exists (`docs/mega/pipeline-cells.md` 119 +
//! `docs/mega/production-cells.md` 74). This write-only slice
//! writes code for every remaining cell in its workstreams:
//! 531 cells across 13 workstreams. Nothing here
//! is closed or counted; each cell is classified Model /
//! Partial / Blocked with its honest gap, and the dimension
//! engines in `write_g_surfaces`, `write_g_proof` and
//! `write_g_harden` carry the logic + tests. Profiles are
//! concrete per workstream (distinct command, panel, formats,
//! preset, budgets, acceptance and proof artifact), and the
//! engines reject cross-workstream misuse; this is not a
//! seeded generic envelope and must not be counted as one.
//! Not wired into `lib.rs` yet: integrator adds the `pub mod`
//! lines listed in `docs/mega/w-g-cells.md`.

/// One production/cloud workstream with its concrete surface
/// names, budgets and the dimensions prior slices claimed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkstreamProfile {
    /// Cell range base: cell id = base + dimension - 1.
    pub base: u32,
    pub code: &'static str,
    pub title: &'static str,
    pub outcome: &'static str,
    pub non_goal: &'static str,
    pub user: &'static str,
    pub entity: &'static str,
    pub id_prefix: &'static str,
    pub command: &'static str,
    pub script_fn: &'static str,
    pub panel: &'static str,
    pub mcp_tool: &'static str,
    pub format_in: &'static str,
    pub format_out: &'static str,
    pub preset: &'static str,
    pub cli: &'static str,
    pub chunk_unit: &'static str,
    pub cache_ns: &'static str,
    pub telemetry: &'static str,
    pub cost_unit: &'static str,
    pub approval: &'static str,
    pub backup: &'static str,
    pub lock_key: &'static str,
    pub hook: &'static str,
    pub interop: &'static str,
    pub asset_kind: &'static str,
    pub privacy: &'static str,
    pub deprecated: &'static str,
    pub gate: &'static str,
    pub acceptance: &'static str,
    pub proof: &'static str,
    pub owner_role: &'static str,
    pub runbook: &'static str,
    pub tutorial: &'static str,
    pub doc: &'static str,
    pub golden: &'static str,
    pub label_bn: &'static str,
    pub loss: &'static str,
    pub capability: &'static str,
    pub metric: &'static str,
    pub undo: &'static str,
    pub collab: &'static str,
    pub migration: &'static str,
    pub budget_ms: u64,
    pub memory_mb: u64,
    /// Dimensions claimed code-exists by prior slices.
    pub claimed: &'static [u8],
}

pub const PROFILES: &[WorkstreamProfile] = &[
    WorkstreamProfile {
        base: 8151,
        code: "G04",
        title: "Versioning, diff, merge",
        outcome: "Semantic diffs and merge assistance work for scenes, rigs, scripts and animation.",
        non_goal: "No text-line merge of binary assets.",
        user: "Animator merging a client variant branch.",
        entity: "revision",
        id_prefix: "g04-",
        command: "revision_merge",
        script_fn: "revision_merge",
        panel: "Revision Merge",
        mcp_tool: "revision_merge",
        format_in: "revision-map",
        format_out: "merge-result",
        preset: "merge-three-way",
        cli: "rustmotion revision merge",
        chunk_unit: "entity-set",
        cache_ns: "revision-cache",
        telemetry: "revision_merge_completed",
        cost_unit: "revision-second",
        approval: "conflict-resolution",
        backup: "revision-snapshot",
        lock_key: "revision-id",
        hook: "on_revision_merged",
        interop: "semantic-diff-json",
        asset_kind: "scene/rig/script",
        privacy: "author-identity",
        deprecated: "snapshot_v1",
        gate: "g04-release-gate",
        acceptance: "branch-merge-conflict",
        proof: "merge-conflict-fixtures",
        owner_role: "versioning-owner",
        runbook: "Versioning, diff, merge runbook",
        tutorial: "tutorial-revision_merge",
        doc: "docs/mega/w-g-cells.md#g04",
        golden: "merge-conflict-manifest",
        label_bn: "সংস্করণ মার্জ",
        loss: "conflicts never auto-resolved silently",
        capability: "revision.merge",
        metric: "merge_conflict_count",
        undo: "undo_revision_merge",
        collab: "entity-diff",
        migration: "revision-v1-to-v2",
        budget_ms: 1500,
        memory_mb: 512,
        claimed: &[2, 3, 9, 10, 11, 15, 18, 19, 20, 21, 39, 40],
    },
    WorkstreamProfile {
        base: 8201,
        code: "G05",
        title: "Review and approval",
        outcome: "Comments, annotations, approvals and review packages are frame-accurate.",
        non_goal: "No hosted review service in this slice.",
        user: "Director approving shots for delivery.",
        entity: "review",
        id_prefix: "g05-",
        command: "review_approve",
        script_fn: "review_approve",
        panel: "Review Queue",
        mcp_tool: "review_approve",
        format_in: "review-package",
        format_out: "approval-record",
        preset: "review-quorum-2",
        cli: "rustmotion review approve",
        chunk_unit: "shot-set",
        cache_ns: "review-cache",
        telemetry: "review_approve_completed",
        cost_unit: "review-second",
        approval: "final-delivery-approval",
        backup: "review-archive",
        lock_key: "review-id",
        hook: "on_review_approved",
        interop: "review-package-tar",
        asset_kind: "shot/scene/delivery",
        privacy: "reviewer-identity",
        deprecated: "share_link_v1",
        gate: "g05-release-gate",
        acceptance: "frame-accurate-approval",
        proof: "review-workflow-acceptance",
        owner_role: "review-owner",
        runbook: "Review and approval runbook",
        tutorial: "tutorial-review_approve",
        doc: "docs/mega/w-g-cells.md#g05",
        golden: "review-package-manifest",
        label_bn: "পর্যালোচনা অনুমোদন",
        loss: "annotations without camera metadata downgraded",
        capability: "review.approve",
        metric: "approval_latency_ms",
        undo: "undo_review_approve",
        collab: "frame-annotation",
        migration: "review-v1-to-v2",
        budget_ms: 1000,
        memory_mb: 256,
        claimed: &[2, 3, 9, 10, 15, 16, 19, 21, 38, 44],
    },
    WorkstreamProfile {
        base: 8251,
        code: "G06",
        title: "Job queue",
        outcome: "Durable jobs, priorities, leases, retries and cancellation are reliable.",
        non_goal: "No hosted multi-tenant queue service.",
        user: "Producer submitting overnight renders.",
        entity: "job",
        id_prefix: "g06-",
        command: "job_submit",
        script_fn: "job_submit",
        panel: "Job Queue",
        mcp_tool: "job_submit",
        format_in: "job-spec",
        format_out: "job-record",
        preset: "queue-fair-share",
        cli: "rustmotion job submit",
        chunk_unit: "job-unit",
        cache_ns: "job-cache",
        telemetry: "job_submit_completed",
        cost_unit: "job-second",
        approval: "queue-purge-approval",
        backup: "queue-journal",
        lock_key: "job-id",
        hook: "on_job_completed",
        interop: "job-json",
        asset_kind: "render/encode/analysis",
        privacy: "tenant-id",
        deprecated: "job_submit_v1",
        gate: "g06-release-gate",
        acceptance: "queue-chaos-recovery",
        proof: "queue-chaos-recovery-tests",
        owner_role: "job-queue-owner",
        runbook: "Job queue runbook",
        tutorial: "tutorial-job_submit",
        doc: "docs/mega/w-g-cells.md#g06",
        golden: "queue-recovery-manifest",
        label_bn: "কাজের সারি",
        loss: "no exactly-once claim for side effects",
        capability: "job.submit",
        metric: "queue_wait_ms",
        undo: "undo_job_submit",
        collab: "job-comment",
        migration: "job-v1-to-v2",
        budget_ms: 500,
        memory_mb: 256,
        claimed: &[2, 3, 9, 10, 11, 15, 16, 18, 21, 32, 40],
    },
    WorkstreamProfile {
        base: 8301,
        code: "G07",
        title: "Worker fleet",
        outcome: "CPU/GPU workers register capabilities, health and capacity safely.",
        non_goal: "No autoscale actuator or cloud provisioning.",
        user: "Operator running a small render farm.",
        entity: "worker",
        id_prefix: "g07-",
        command: "worker_register",
        script_fn: "worker_register",
        panel: "Worker Fleet",
        mcp_tool: "worker_register",
        format_in: "worker-capabilities",
        format_out: "worker-record",
        preset: "fleet-gpu-first",
        cli: "rustmotion worker register",
        chunk_unit: "worker-slot",
        cache_ns: "worker-cache",
        telemetry: "worker_register_completed",
        cost_unit: "worker-second",
        approval: "worker-drain-approval",
        backup: "fleet-registry",
        lock_key: "worker-id",
        hook: "on_worker_drained",
        interop: "capabilities-json",
        asset_kind: "cpu/gpu/codec",
        privacy: "host-identity",
        deprecated: "worker_register_v1",
        gate: "g07-release-gate",
        acceptance: "worker-lifecycle-drain",
        proof: "worker-lifecycle-suite",
        owner_role: "worker-fleet-owner",
        runbook: "Worker fleet runbook",
        tutorial: "tutorial-worker_register",
        doc: "docs/mega/w-g-cells.md#g07",
        golden: "worker-lifecycle-manifest",
        label_bn: "কর্মী বহর",
        loss: "software fallback labelled, never silent",
        capability: "worker.register",
        metric: "worker_heartbeat_age_ms",
        undo: "undo_worker_register",
        collab: "worker-note",
        migration: "worker-v1-to-v2",
        budget_ms: 500,
        memory_mb: 256,
        claimed: &[2, 9, 10, 12, 13, 14, 16, 21, 32, 34],
    },
    WorkstreamProfile {
        base: 8351,
        code: "G08",
        title: "Distributed render",
        outcome: "Chunks are scheduled, verified, assembled and resumed without silent corruption.",
        non_goal: "CI is proof/preview only, not a production render farm.",
        user: "Producer rendering on the studio GPU PC.",
        entity: "chunk",
        id_prefix: "g08-",
        command: "render_chunk_submit",
        script_fn: "render_chunk_submit",
        panel: "Distributed Render",
        mcp_tool: "render_chunk_submit",
        format_in: "sealed-render-plan",
        format_out: "chunk-manifest",
        preset: "render-64-chunk",
        cli: "rustmotion render chunk submit",
        chunk_unit: "frame-chunk",
        cache_ns: "chunk-cache",
        telemetry: "render_chunk_submit_completed",
        cost_unit: "chunk-second",
        approval: "assembly-approval",
        backup: "chunk-store",
        lock_key: "chunk-id",
        hook: "on_chunk_verified",
        interop: "chunk-manifest-json",
        asset_kind: "frame-sequence",
        privacy: "tenant-id",
        deprecated: "render_chunk_v1",
        gate: "g08-release-gate",
        acceptance: "distributed-render-assembly",
        proof: "distributed-render-acceptance",
        owner_role: "distributed-render-owner",
        runbook: "Distributed render runbook",
        tutorial: "tutorial-render_chunk_submit",
        doc: "docs/mega/w-g-cells.md#g08",
        golden: "assembly-manifest",
        label_bn: "বিতরণকৃত রেন্ডার",
        loss: "missing chunks refuse assembly",
        capability: "render.chunk",
        metric: "chunk_render_ms",
        undo: "undo_render_chunk_submit",
        collab: "chunk-comment",
        migration: "chunk-v1-to-v2",
        budget_ms: 30000,
        memory_mb: 2048,
        claimed: &[2, 3, 9, 10, 11, 15, 16, 18, 21, 32, 39, 40],
    },
    WorkstreamProfile {
        base: 8401,
        code: "G09",
        title: "Artifact storage",
        outcome: "Frames, caches, manifests and final outputs are content-addressed and retained correctly.",
        non_goal: "No hosted object-storage service claimed.",
        user: "Pipeline engineer auditing render outputs.",
        entity: "artifact",
        id_prefix: "g09-",
        command: "artifact_commit",
        script_fn: "artifact_commit",
        panel: "Artifact Store",
        mcp_tool: "artifact_commit",
        format_in: "artifact-bytes",
        format_out: "artifact-manifest",
        preset: "artifact-content-addressed",
        cli: "rustmotion artifact commit",
        chunk_unit: "artifact-object",
        cache_ns: "artifact-cache",
        telemetry: "artifact_commit_completed",
        cost_unit: "artifact-second",
        approval: "artifact-delete-approval",
        backup: "artifact-index",
        lock_key: "artifact-id",
        hook: "on_artifact_committed",
        interop: "object-storage-uri",
        asset_kind: "frame/cache/manifest",
        privacy: "tenant-id",
        deprecated: "artifact_put_v1",
        gate: "g09-release-gate",
        acceptance: "artifact-integrity-lifecycle",
        proof: "artifact-integrity-tests",
        owner_role: "artifact-storage-owner",
        runbook: "Artifact storage runbook",
        tutorial: "tutorial-artifact_commit",
        doc: "docs/mega/w-g-cells.md#g09",
        golden: "artifact-integrity-manifest",
        label_bn: "আর্টিফ্যাক্ট সংরক্ষণ",
        loss: "orphans quarantined, never auto-deleted",
        capability: "artifact.commit",
        metric: "artifact_commit_ms",
        undo: "undo_artifact_commit",
        collab: "artifact-note",
        migration: "artifact-v1-to-v2",
        budget_ms: 2000,
        memory_mb: 1024,
        claimed: &[2, 3, 9, 10, 11, 13, 15, 21, 33, 39, 44],
    },
    WorkstreamProfile {
        base: 8451,
        code: "G10",
        title: "Cost and budget",
        outcome: "Jobs estimate and enforce compute, storage and egress budgets.",
        non_goal: "No billing or payment processing.",
        user: "Producer capping an expensive production.",
        entity: "budget",
        id_prefix: "g10-",
        command: "budget_reserve",
        script_fn: "budget_reserve",
        panel: "Cost & Budget",
        mcp_tool: "budget_reserve",
        format_in: "cost-estimate",
        format_out: "budget-ledger",
        preset: "budget-hard-stop",
        cli: "rustmotion budget reserve",
        chunk_unit: "cost-unit",
        cache_ns: "budget-cache",
        telemetry: "budget_reserve_completed",
        cost_unit: "budget-second",
        approval: "budget-override-approval",
        backup: "budget-ledger-backup",
        lock_key: "budget-id",
        hook: "on_budget_exceeded",
        interop: "cost-json",
        asset_kind: "compute/storage/egress",
        privacy: "tenant-billing",
        deprecated: "cost_estimate_v1",
        gate: "g10-release-gate",
        acceptance: "cost-cap-simulation",
        proof: "cost-simulation-cap-tests",
        owner_role: "cost-owner",
        runbook: "Cost and budget runbook",
        tutorial: "tutorial-budget_reserve",
        doc: "docs/mega/w-g-cells.md#g10",
        golden: "cost-cap-manifest",
        label_bn: "খরচ ও বাজেট",
        loss: "rates are caller-supplied, never invented",
        capability: "budget.reserve",
        metric: "budget_reserved_milli",
        undo: "undo_budget_reserve",
        collab: "budget-comment",
        migration: "budget-v1-to-v2",
        budget_ms: 250,
        memory_mb: 128,
        claimed: &[2, 9, 10, 16, 21, 37, 38],
    },
    WorkstreamProfile {
        base: 8501,
        code: "G11",
        title: "Multi-tenant",
        outcome: "Projects, caches, logs and artifacts are isolated when hosted.",
        non_goal: "No hosted deployment or account system.",
        user: "Studio admin hosting multiple productions.",
        entity: "tenant",
        id_prefix: "g11-",
        command: "tenant_isolate_check",
        script_fn: "tenant_isolate_check",
        panel: "Tenant Isolation",
        mcp_tool: "tenant_isolate_check",
        format_in: "tenant-scope",
        format_out: "isolation-report",
        preset: "tenant-strict",
        cli: "rustmotion tenant isolate check",
        chunk_unit: "tenant-scope-unit",
        cache_ns: "tenant-cache",
        telemetry: "tenant_isolate_check_completed",
        cost_unit: "tenant-second",
        approval: "tenant-export-approval",
        backup: "tenant-backup",
        lock_key: "tenant-id",
        hook: "on_tenant_exported",
        interop: "tenant-json",
        asset_kind: "project/cache/log/artifact",
        privacy: "tenant-data",
        deprecated: "tenant_scope_v1",
        gate: "g11-release-gate",
        acceptance: "tenant-isolation-matrix",
        proof: "tenant-isolation-matrix",
        owner_role: "multi-tenant-owner",
        runbook: "Multi-tenant runbook",
        tutorial: "tutorial-tenant_isolate_check",
        doc: "docs/mega/w-g-cells.md#g11",
        golden: "tenant-isolation-manifest",
        label_bn: "বহু ভাড়াটে",
        loss: "no hosted service claimed in this slice",
        capability: "tenant.isolate",
        metric: "isolation_check_ms",
        undo: "undo_tenant_isolate_check",
        collab: "tenant-note",
        migration: "tenant-v1-to-v2",
        budget_ms: 250,
        memory_mb: 128,
        claimed: &[2, 9, 10, 14, 15, 21, 44],
    },
    WorkstreamProfile {
        base: 8551,
        code: "G12",
        title: "Secrets and sandbox",
        outcome: "Credentials are scoped and worker execution has explicit boundaries.",
        non_goal: "No vault service or OS confinement claimed.",
        user: "Operator injecting scoped credentials into workers.",
        entity: "secret-ref",
        id_prefix: "g12-",
        command: "secret_inject_plan",
        script_fn: "secret_inject_plan",
        panel: "Secrets & Sandbox",
        mcp_tool: "secret_inject_plan",
        format_in: "secret-reference",
        format_out: "injection-plan",
        preset: "sandbox-allowlist",
        cli: "rustmotion secret inject plan",
        chunk_unit: "worker-task",
        cache_ns: "secret-ref-cache",
        telemetry: "secret_inject_plan_completed",
        cost_unit: "secret-ref-second",
        approval: "secret-rotation-approval",
        backup: "secret-reference-index",
        lock_key: "secret-ref-id",
        hook: "on_secret_rotated",
        interop: "secret-ref-uri",
        asset_kind: "credential-reference",
        privacy: "secret-value",
        deprecated: "secret_env_v1",
        gate: "g12-release-gate",
        acceptance: "secret-leak-sandbox",
        proof: "secret-leak-sandbox-tests",
        owner_role: "security-owner",
        runbook: "Secrets and sandbox runbook",
        tutorial: "tutorial-secret_inject_plan",
        doc: "docs/mega/w-g-cells.md#g12",
        golden: "secret-leak-manifest",
        label_bn: "গোপনীয়তা ও স্যান্ডবক্স",
        loss: "secret values never enter manifests or logs",
        capability: "secret.inject",
        metric: "secret_scan_ms",
        undo: "undo_secret_inject_plan",
        collab: "security-note",
        migration: "secret-v1-to-v2",
        budget_ms: 250,
        memory_mb: 128,
        claimed: &[2, 9, 10, 14, 15, 21, 44],
    },
    WorkstreamProfile {
        base: 8601,
        code: "G13",
        title: "Observability and SRE",
        outcome: "Queue, workers, renders and storage have actionable telemetry and SLOs.",
        non_goal: "No hosted metrics service claimed.",
        user: "Operator on call for the render pipeline.",
        entity: "signal",
        id_prefix: "g13-",
        command: "observability_snapshot",
        script_fn: "observability_snapshot",
        panel: "Operations",
        mcp_tool: "observability_snapshot",
        format_in: "metrics-snapshot",
        format_out: "slo-report",
        preset: "slo-production",
        cli: "rustmotion observability snapshot",
        chunk_unit: "signal-window",
        cache_ns: "signal-cache",
        telemetry: "observability_snapshot_completed",
        cost_unit: "signal-second",
        approval: "alert-silence-approval",
        backup: "signal-archive",
        lock_key: "signal-id",
        hook: "on_slo_breached",
        interop: "metrics-json",
        asset_kind: "queue/worker/render/storage",
        privacy: "tenant-id",
        deprecated: "metrics_v1",
        gate: "g13-release-gate",
        acceptance: "slo-breach-drill",
        proof: "operations-dashboard-runbooks",
        owner_role: "sre-owner",
        runbook: "Observability and SRE runbook",
        tutorial: "tutorial-observability_snapshot",
        doc: "docs/mega/w-g-cells.md#g13",
        golden: "slo-report-manifest",
        label_bn: "পর্যবেক্ষণ",
        loss: "synthetic samples never labelled measured",
        capability: "observability.read",
        metric: "slo_burn_milli",
        undo: "undo_observability_snapshot",
        collab: "incident-note",
        migration: "signal-v1-to-v2",
        budget_ms: 500,
        memory_mb: 256,
        claimed: &[2, 10, 15, 16, 21, 26, 50],
    },
    WorkstreamProfile {
        base: 8651,
        code: "G14",
        title: "Backup and recovery",
        outcome: "Projects and artifacts survive crashes, corruption and accidental deletion.",
        non_goal: "No hosted backup service claimed.",
        user: "Producer recovering a deleted production.",
        entity: "backup",
        id_prefix: "g14-",
        command: "backup_restore_plan",
        script_fn: "backup_restore_plan",
        panel: "Backup & Recovery",
        mcp_tool: "backup_restore_plan",
        format_in: "backup-manifest",
        format_out: "restore-report",
        preset: "backup-verified",
        cli: "rustmotion backup restore plan",
        chunk_unit: "backup-object",
        cache_ns: "backup-cache",
        telemetry: "backup_restore_plan_completed",
        cost_unit: "backup-second",
        approval: "restore-approval",
        backup: "backup-catalog",
        lock_key: "backup-id",
        hook: "on_restore_completed",
        interop: "backup-manifest-json",
        asset_kind: "project/artifact/journal",
        privacy: "tenant-data",
        deprecated: "backup_v1",
        gate: "g14-release-gate",
        acceptance: "restore-drill-corruption",
        proof: "restore-drill-report",
        owner_role: "recovery-owner",
        runbook: "Backup and recovery runbook",
        tutorial: "tutorial-backup_restore_plan",
        doc: "docs/mega/w-g-cells.md#g14",
        golden: "restore-drill-manifest",
        label_bn: "ব্যাকআপ পুনরুদ্ধার",
        loss: "corrupt backups refuse restore",
        capability: "backup.restore",
        metric: "restore_duration_ms",
        undo: "undo_backup_restore_plan",
        collab: "recovery-note",
        migration: "backup-v1-to-v2",
        budget_ms: 5000,
        memory_mb: 1024,
        claimed: &[2, 3, 9, 15, 18, 21, 39],
    },
    WorkstreamProfile {
        base: 8901,
        code: "G19",
        title: "Pipeline automation",
        outcome: "CLI, MCP, CI, webhooks and scheduled jobs automate the production pipeline.",
        non_goal: "No hosted scheduler claimed.",
        user: "Pipeline engineer automating nightly renders.",
        entity: "automation",
        id_prefix: "g19-",
        command: "pipeline_automation_run",
        script_fn: "pipeline_automation_run",
        panel: "Pipeline Automation",
        mcp_tool: "pipeline_automation_run",
        format_in: "automation-spec",
        format_out: "automation-report",
        preset: "automation-scheduled",
        cli: "rustmotion pipeline automation run",
        chunk_unit: "automation-step",
        cache_ns: "automation-cache",
        telemetry: "pipeline_automation_run_completed",
        cost_unit: "automation-second",
        approval: "automation-enable-approval",
        backup: "automation-journal",
        lock_key: "automation-id",
        hook: "on_automation_failed",
        interop: "webhook-json",
        asset_kind: "cli/mcp/ci/webhook",
        privacy: "tenant-id",
        deprecated: "webhook_v1",
        gate: "g19-release-gate",
        acceptance: "automation-acceptance-run",
        proof: "automation-acceptance-scenario",
        owner_role: "automation-owner",
        runbook: "Pipeline automation runbook",
        tutorial: "tutorial-pipeline_automation_run",
        doc: "docs/mega/w-g-cells.md#g19",
        golden: "automation-acceptance-manifest",
        label_bn: "পাইপলাইন অটোমেশন",
        loss: "scheduled runs never bypass approval gates",
        capability: "pipeline.automate",
        metric: "automation_step_ms",
        undo: "undo_pipeline_automation_run",
        collab: "automation-note",
        migration: "automation-v1-to-v2",
        budget_ms: 1000,
        memory_mb: 256,
        claimed: &[2, 4, 7, 9, 10, 15, 21, 29, 38, 45],
    },
    WorkstreamProfile {
        base: 8951,
        code: "G20",
        title: "Production acceptance",
        outcome: "A complete 3D production runs from source to verified delivery.",
        non_goal: "No studio-quality claim without human eyes.",
        user: "Producer signing off a complete production.",
        entity: "production",
        id_prefix: "g20-",
        command: "production_acceptance_run",
        script_fn: "production_acceptance_run",
        panel: "Production Acceptance",
        mcp_tool: "production_acceptance_run",
        format_in: "production-source",
        format_out: "signed-manifest-bundle",
        preset: "acceptance-full",
        cli: "rustmotion production acceptance run",
        chunk_unit: "production-stage",
        cache_ns: "production-cache",
        telemetry: "production_acceptance_run_completed",
        cost_unit: "production-second",
        approval: "production-signoff-approval",
        backup: "production-archive",
        lock_key: "production-id",
        hook: "on_production_signed",
        interop: "manifest-bundle-json",
        asset_kind: "scene-to-delivery",
        privacy: "tenant-data",
        deprecated: "acceptance_v1",
        gate: "g20-release-gate",
        acceptance: "source-to-delivery-acceptance",
        proof: "signed-production-manifest",
        owner_role: "production-owner",
        runbook: "Production acceptance runbook",
        tutorial: "tutorial-production_acceptance_run",
        doc: "docs/mega/w-g-cells.md#g20",
        golden: "production-acceptance-manifest",
        label_bn: "উৎপাদন গ্রহণ",
        loss: "green CI never replaces the human verdict",
        capability: "production.accept",
        metric: "acceptance_duration_ms",
        undo: "undo_production_acceptance_run",
        collab: "production-note",
        migration: "production-v1-to-v2",
        budget_ms: 120000,
        memory_mb: 4096,
        claimed: &[2, 9, 15, 21, 47, 48, 49, 50],
    },
];

/// Honest status of a remaining cell in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellClass {
    /// Logic + tests written here; integrator wiring + CI.
    Model,
    /// Logic written; a named host/surface gap remains.
    Partial,
    /// Needs human, hardware or an external service.
    Blocked,
}

impl CellClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Partial => "partial",
            Self::Blocked => "blocked",
        }
    }
}

/// One delivery dimension (D01..D50) and where its remaining
/// -cell logic lives in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DimensionInfo {
    pub dim: u8,
    pub name: &'static str,
    pub class: CellClass,
    pub gap: &'static str,
    pub evidence: &'static str,
}

pub const DIMENSIONS: &[DimensionInfo] = &[
    DimensionInfo {
        dim: 1,
        name: "User outcome and scope",
        class: CellClass::Model,
        gap: "prose outcome validated in code; product sign-off is human",
        evidence: "write_g_surfaces::outcome_spec",
    },
    DimensionInfo {
        dim: 3,
        name: "Stable identity and references",
        class: CellClass::Partial,
        gap: "id rules + checksum in code; host adoption of ids owed",
        evidence: "write_g_harden::make_id",
    },
    DimensionInfo {
        dim: 4,
        name: "Command and session API",
        class: CellClass::Partial,
        gap: "typed command/result/event/undo model; session registry wiring owed",
        evidence: "write_g_surfaces::apply_command",
    },
    DimensionInfo {
        dim: 5,
        name: "RMScript API",
        class: CellClass::Partial,
        gap: "script surface + capability check; rm-script builtin wiring owed",
        evidence: "write_g_surfaces::check_script_call",
    },
    DimensionInfo {
        dim: 6,
        name: "Editor surface",
        class: CellClass::Partial,
        gap: "panel contract; editor mounting + real-display verdict owed",
        evidence: "write_g_surfaces::editor_surface",
    },
    DimensionInfo {
        dim: 7,
        name: "Agent and MCP tool",
        class: CellClass::Partial,
        gap: "tool schema + approval gate; MCP registry wiring owed",
        evidence: "write_g_surfaces::check_mcp_call",
    },
    DimensionInfo {
        dim: 8,
        name: "Import and export",
        class: CellClass::Partial,
        gap: "formats, loss report and round-trip judge; executor wiring owed",
        evidence: "write_g_harden::roundtrip_judge",
    },
    DimensionInfo {
        dim: 9,
        name: "Validation and preflight",
        class: CellClass::Model,
        gap: "preflight blockers computed from caller facts",
        evidence: "write_g_harden::preflight",
    },
    DimensionInfo {
        dim: 10,
        name: "Error taxonomy",
        class: CellClass::Model,
        gap: "stable codes, retryability and ownership table",
        evidence: "write_g_harden::error_taxonomy",
    },
    DimensionInfo {
        dim: 11,
        name: "Determinism",
        class: CellClass::Model,
        gap: "canonical ordering + deterministic hash",
        evidence: "write_g_harden::determinism_hash",
    },
    DimensionInfo {
        dim: 12,
        name: "Performance budget",
        class: CellClass::Partial,
        gap: "budget + percentile judge; measured samples on real hardware owed",
        evidence: "write_g_proof::budget_judge",
    },
    DimensionInfo {
        dim: 13,
        name: "Memory budget",
        class: CellClass::Partial,
        gap: "bounded cache + eviction; live usage accounting owed",
        evidence: "write_g_harden::BoundedCache",
    },
    DimensionInfo {
        dim: 14,
        name: "Security and capability",
        class: CellClass::Partial,
        gap: "capability gate + path allowlist; OS/host enforcement owed",
        evidence: "write_g_harden::capability_gate",
    },
    DimensionInfo {
        dim: 15,
        name: "Audit and provenance",
        class: CellClass::Partial,
        gap: "hash-chained provenance; host emission owed",
        evidence: "write_g_harden::ProvenanceChain",
    },
    DimensionInfo {
        dim: 16,
        name: "Observability",
        class: CellClass::Partial,
        gap: "snapshot/log-attribution model; exporter owed",
        evidence: "write_g_harden::observability_snapshot",
    },
    DimensionInfo {
        dim: 17,
        name: "Accessibility and localization",
        class: CellClass::Partial,
        gap: "EN/BN labels, RTL + contrast judge; screen-reader verdict owed",
        evidence: "write_g_harden::a11y_spec",
    },
    DimensionInfo {
        dim: 18,
        name: "Undo and recovery",
        class: CellClass::Partial,
        gap: "undo inverse + recovery plan; host adoption owed",
        evidence: "write_g_harden::recovery_plan",
    },
    DimensionInfo {
        dim: 19,
        name: "Collaboration and diff",
        class: CellClass::Partial,
        gap: "diff/merge model; realtime transport owed",
        evidence: "write_g_harden::merge3",
    },
    DimensionInfo {
        dim: 20,
        name: "Versioning and migration",
        class: CellClass::Partial,
        gap: "migration plan + downgrade refusal; executor owed",
        evidence: "write_g_harden::migration_plan",
    },
    DimensionInfo {
        dim: 22,
        name: "Integration tests",
        class: CellClass::Partial,
        gap: "produce/serialize/parse/judge scenario; host run in CI owed",
        evidence: "write_g_proof::run_integration_model",
    },
    DimensionInfo {
        dim: 23,
        name: "Golden fixtures",
        class: CellClass::Partial,
        gap: "golden manifest hash + judge; fixture recording in CI owed",
        evidence: "write_g_proof::judge_golden",
    },
    DimensionInfo {
        dim: 24,
        name: "Fuzz and property tests",
        class: CellClass::Model,
        gap: "seeded property sweep + malformed-input rejection in tests",
        evidence: "write_g_proof::property_sweep",
    },
    DimensionInfo {
        dim: 25,
        name: "CI gate",
        class: CellClass::Partial,
        gap: "gate evaluator; workflow wiring owed",
        evidence: "write_g_proof::ci_gate",
    },
    DimensionInfo {
        dim: 26,
        name: "Documentation",
        class: CellClass::Model,
        gap: "doc spec with outcome/command/limits/runbook sections",
        evidence: "write_g_surfaces::doc_spec",
    },
    DimensionInfo {
        dim: 27,
        name: "Tutorial and example",
        class: CellClass::Partial,
        gap: "tutorial steps validated; executed walkthrough owed",
        evidence: "write_g_surfaces::tutorial_spec",
    },
    DimensionInfo {
        dim: 28,
        name: "Template and preset",
        class: CellClass::Model,
        gap: "preset with measurable settings, bounds-validated",
        evidence: "write_g_surfaces::preset_spec",
    },
    DimensionInfo {
        dim: 29,
        name: "CLI surface",
        class: CellClass::Partial,
        gap: "CLI descriptor + JSON output judge; CLI wiring owed",
        evidence: "write_g_surfaces::parse_cli_output",
    },
    DimensionInfo {
        dim: 30,
        name: "Web runtime surface",
        class: CellClass::Blocked,
        gap: "tier/fallback model only; browser proof on real device owed",
        evidence: "write_g_surfaces::web_surface",
    },
    DimensionInfo {
        dim: 31,
        name: "Native runtime surface",
        class: CellClass::Partial,
        gap: "native requirements model; real-device verdict owed",
        evidence: "write_g_surfaces::native_surface",
    },
    DimensionInfo {
        dim: 32,
        name: "Distributed worker surface",
        class: CellClass::Partial,
        gap: "chunk/lease/retry/verify plan; worker execution owed",
        evidence: "write_g_surfaces::distributed_plan",
    },
    DimensionInfo {
        dim: 33,
        name: "Cache and streaming",
        class: CellClass::Model,
        gap: "invalidation, LRU eviction and bounded streaming chunks",
        evidence: "write_g_harden::BoundedCache",
    },
    DimensionInfo {
        dim: 34,
        name: "Low-resource fallback",
        class: CellClass::Partial,
        gap: "named quality loss + scaled budgets; device proof owed",
        evidence: "write_g_harden::low_resource_plan",
    },
    DimensionInfo {
        dim: 35,
        name: "Quality tiers",
        class: CellClass::Model,
        gap: "preview/review/final/archival measurable settings",
        evidence: "write_g_harden::quality_tiers",
    },
    DimensionInfo {
        dim: 36,
        name: "Opt-in telemetry",
        class: CellClass::Blocked,
        gap: "consent-gated event schema only; transport/hosted service owed",
        evidence: "write_g_harden::telemetry_event",
    },
    DimensionInfo {
        dim: 37,
        name: "Cost controls",
        class: CellClass::Model,
        gap: "estimate + cap judge with caller-supplied rates",
        evidence: "write_g_harden::cost_estimate",
    },
    DimensionInfo {
        dim: 38,
        name: "Approval gates",
        class: CellClass::Model,
        gap: "approval state machine with quorum and expiry",
        evidence: "write_g_harden::ApprovalGate",
    },
    DimensionInfo {
        dim: 39,
        name: "Backup and recovery",
        class: CellClass::Partial,
        gap: "backup/restore plan + corruption judge; storage executor owed",
        evidence: "write_g_harden::restore_judge",
    },
    DimensionInfo {
        dim: 40,
        name: "Concurrency",
        class: CellClass::Model,
        gap: "compare-and-swap stale rejection + lock ordering",
        evidence: "write_g_harden::VersionedValue",
    },
    DimensionInfo {
        dim: 41,
        name: "Plugin and extension boundary",
        class: CellClass::Partial,
        gap: "capability-scoped hook + compat judge; plugin runtime owed",
        evidence: "write_g_harden::plugin_hook",
    },
    DimensionInfo {
        dim: 42,
        name: "Interoperability and DCC",
        class: CellClass::Blocked,
        gap: "format/loss model only; external DCC execution owed",
        evidence: "write_g_harden::interop_spec",
    },
    DimensionInfo {
        dim: 43,
        name: "Asset pipeline",
        class: CellClass::Partial,
        gap: "identity/hash/relink/license model; pipeline wiring owed",
        evidence: "write_g_harden::asset_pipeline_spec",
    },
    DimensionInfo {
        dim: 44,
        name: "Data privacy",
        class: CellClass::Partial,
        gap: "minimization/redaction/retention/deletion plan; hosted enforcement owed",
        evidence: "write_g_harden::privacy_plan",
    },
    DimensionInfo {
        dim: 45,
        name: "API compatibility",
        class: CellClass::Model,
        gap: "version compatibility judge",
        evidence: "write_g_harden::api_compat",
    },
    DimensionInfo {
        dim: 46,
        name: "Deprecation",
        class: CellClass::Model,
        gap: "deprecation window judge with named successor",
        evidence: "write_g_harden::deprecation_judge",
    },
    DimensionInfo {
        dim: 47,
        name: "Release gate",
        class: CellClass::Partial,
        gap: "release evidence evaluator; signed release owed",
        evidence: "write_g_harden::release_gate",
    },
    DimensionInfo {
        dim: 48,
        name: "Acceptance demo",
        class: CellClass::Blocked,
        gap: "acceptance script validated; end-to-end execution + human verdict owed",
        evidence: "write_g_proof::acceptance_script",
    },
    DimensionInfo {
        dim: 49,
        name: "Proof artifact",
        class: CellClass::Partial,
        gap: "proof manifest produce/verify; CI recording + signing owed",
        evidence: "write_g_proof::proof_bundle",
    },
    DimensionInfo {
        dim: 50,
        name: "Ownership and runbook",
        class: CellClass::Blocked,
        gap: "owner role + runbook only; named human owner owed",
        evidence: "write_g_harden::ownership",
    },
];

pub fn profile(code: &str) -> Option<&'static WorkstreamProfile> {
    PROFILES.iter().find(|p| p.code == code)
}

pub fn dimension(dim: u8) -> Option<&'static DimensionInfo> {
    DIMENSIONS.iter().find(|d| d.dim == dim)
}

/// Cell id for a workstream dimension: base + dim - 1.
pub fn cell_id(p: &WorkstreamProfile, dim: u8) -> u32 {
    p.base + u32::from(dim) - 1
}

pub fn is_claimed(p: &WorkstreamProfile, dim: u8) -> bool {
    p.claimed.contains(&dim)
}

/// Dimensions not claimed by prior slices, ascending.
pub fn remaining_dims(p: &WorkstreamProfile) -> Vec<u8> {
    (1..=50u8).filter(|d| !is_claimed(p, *d)).collect()
}

/// Every remaining cell in this slice:
/// (workstream code, dimension, cell id, class), sorted.
pub fn all_remaining_cells() -> Vec<(&'static str, u8, u32, CellClass)> {
    let mut cells = Vec::new();
    for p in PROFILES {
        for dim in remaining_dims(p) {
            let class = dimension(dim).map_or(CellClass::Blocked, |d| d.class);
            cells.push((p.code, dim, cell_id(p, dim), class));
        }
    }
    cells.sort_by_key(|c| c.2);
    cells
}

/// Structural validation of the catalog itself. Returns the
/// remaining-cell count on success.
pub fn validate_catalog() -> Result<usize, String> {
    let mut commands = Vec::new();
    let mut panels = Vec::new();
    let mut acceptances = Vec::new();
    let mut proofs = Vec::new();
    let mut goldens = Vec::new();
    for p in PROFILES {
        if !(8001..=8951).contains(&p.base) || (p.base - 8001) % 50 != 0 {
            return Err(format!("{}: bad base {}", p.code, p.base));
        }
        let fields = [
            p.title,
            p.outcome,
            p.non_goal,
            p.user,
            p.entity,
            p.command,
            p.panel,
            p.format_in,
            p.format_out,
            p.preset,
            p.cli,
            p.chunk_unit,
            p.approval,
            p.backup,
            p.hook,
            p.interop,
            p.privacy,
            p.deprecated,
            p.acceptance,
            p.proof,
            p.owner_role,
            p.golden,
            p.label_bn,
            p.loss,
            p.capability,
            p.metric,
            p.undo,
            p.collab,
            p.migration,
        ];
        if fields.iter().any(|f| f.trim().is_empty()) {
            return Err(format!("{}: empty profile field", p.code));
        }
        if p.format_in == p.format_out {
            return Err(format!("{}: format_in == format_out", p.code));
        }
        if p.budget_ms == 0 || p.memory_mb == 0 {
            return Err(format!("{}: zero budget", p.code));
        }
        let mut claimed = p.claimed.to_vec();
        claimed.sort_unstable();
        claimed.dedup();
        if claimed.len() != p.claimed.len() || claimed.iter().any(|d| !(1..=50).contains(d)) {
            return Err(format!("{}: claimed dims not unique in 1..=50", p.code));
        }
        if remaining_dims(p).len() + p.claimed.len() != 50 {
            return Err(format!("{}: remaining + claimed != 50", p.code));
        }
        for dim in remaining_dims(p) {
            if dimension(dim).is_none() {
                return Err(format!("{}: no dimension info for D{dim:02}", p.code));
            }
        }
        commands.push(p.command);
        panels.push(p.panel);
        acceptances.push(p.acceptance);
        proofs.push(p.proof);
        goldens.push(p.golden);
    }
    for (name, mut values) in [
        ("command", commands),
        ("panel", panels),
        ("acceptance", acceptances),
        ("proof", proofs),
        ("golden", goldens),
    ] {
        values.sort_unstable();
        values.dedup();
        if values.len() != PROFILES.len() {
            return Err(format!("duplicate {name} across workstreams"));
        }
    }
    let cells = all_remaining_cells();
    let mut ids: Vec<u32> = cells.iter().map(|c| c.2).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != cells.len() {
        return Err("duplicate remaining cell id".to_string());
    }
    if ids.iter().any(|id| !(8001..=9000).contains(id)) {
        return Err("remaining cell id outside RM-8001..9000".to_string());
    }
    Ok(cells.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_validates_and_counts_remaining_cells() {
        assert_eq!(PROFILES.len(), 13);
        assert_eq!(validate_catalog(), Ok(531));
        assert_eq!(all_remaining_cells().len(), 531);
    }

    #[test]
    fn remaining_never_overlaps_claimed() {
        for p in PROFILES {
            for dim in remaining_dims(p) {
                assert!(!is_claimed(p, dim), "{} D{dim:02}", p.code);
                assert!((8001..=9000).contains(&cell_id(p, dim)));
            }
            // D02 (domain model) and D21 (unit tests) were
            // claimed for every G workstream by prior slices.
            assert!(is_claimed(p, 2) && is_claimed(p, 21), "{}", p.code);
        }
    }

    #[test]
    fn classes_are_honest_and_tallied() {
        let cells = all_remaining_cells();
        let count = |class: CellClass| cells.iter().filter(|c| c.3 == class).count();
        assert_eq!(
            count(CellClass::Model) + count(CellClass::Partial) + count(CellClass::Blocked),
            531
        );
        // Blocked cells exist (web/telemetry/DCC/acceptance/
        // ownership) and are never relabelled model.
        assert!(count(CellClass::Blocked) > 0);
        for dim in [30u8, 36, 42, 48, 50] {
            assert_eq!(dimension(dim).unwrap().class, CellClass::Blocked);
        }
    }

    #[test]
    fn profiles_are_concrete_not_seeded() {
        // Distinct commands/panels/acceptance/proof/golden are
        // enforced by validate_catalog; spot-check outcomes
        // differ too.
        let mut outcomes: Vec<&str> = PROFILES.iter().map(|p| p.outcome).collect();
        outcomes.sort_unstable();
        outcomes.dedup();
        assert_eq!(outcomes.len(), PROFILES.len());
    }
}
