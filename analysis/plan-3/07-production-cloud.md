# Domain G — Production Pipeline & Cloud

Range: RM-8001 to RM-9000. 20 workstreams × 50 dimensions. Goal: turn authored 3D scenes into reliable, auditable, distributable productions.

| Workstream | Cell range | Major outcome | Proof artifact |
| --- | --- | --- | --- |
| G01 Asset ingestion | RM-8001–RM-8050 | Assets are imported, hashed, validated, deduplicated, and relinked safely. | Asset pipeline conformance suite. |
| G02 DCC interchange | RM-8051–RM-8100 | glTF, USD, Blender, and other exchanges preserve production data where supported. | DCC round-trip fixtures. |
| G03 Project format | RM-8101–RM-8150 | Scenes, sequences, assets, rigs, scripts, and render settings share a versioned format. | Format schema and migration suite. |
| G04 Versioning, diff, merge | RM-8151–RM-8200 | Semantic diffs and merge assistance work for scenes, rigs, scripts, and animation. | Merge conflict fixture set. |
| G05 Review and approval | RM-8201–RM-8250 | Comments, annotations, approvals, and review packages are frame-accurate. | Review workflow acceptance test. |
| G06 Job queue | RM-8251–RM-8300 | Durable jobs, priorities, leases, retries, and cancellation are reliable. | Queue chaos and recovery tests. |
| G07 Worker fleet | RM-8301–RM-8350 | CPU/GPU workers register capabilities, health, and capacity safely. | Worker lifecycle test suite. |
| G08 Distributed render | RM-8351–RM-8400 | Chunks are scheduled, verified, assembled, and resumed without silent corruption. | Distributed render acceptance run. |
| G09 Artifact storage | RM-8401–RM-8450 | Frames, caches, manifests, and final outputs are content-addressed and retained correctly. | Artifact integrity and lifecycle tests. |
| G10 Cost and budget | RM-8451–RM-8500 | Jobs estimate and enforce compute, storage, and egress budgets. | Cost simulation and cap tests. |
| G11 Multi-tenant | RM-8501–RM-8550 | Projects, caches, logs, and artifacts are isolated when hosted. | Tenant isolation test matrix. |
| G12 Secrets and sandbox | RM-8551–RM-8600 | Credentials are scoped and worker execution has explicit boundaries. | Secret-leak and sandbox tests. |
| G13 Observability and SRE | RM-8601–RM-8650 | Queue, workers, renders, and storage have actionable telemetry and SLOs. | Operations dashboard and runbooks. |
| G14 Backup and recovery | RM-8651–RM-8700 | Projects and artifacts survive crashes, corruption, and accidental deletion. | Restore drill and recovery report. |
| G15 Encoding and finishing | RM-8701–RM-8750 | Video, audio, subtitles, color, and metadata are finished into verified deliverables. | End-to-end finishing fixture. |
| G16 Audio and subtitles | RM-8751–RM-8800 | Mixing, loudness, shaping, placement, burn-in, and soft-subtitle tracks are production-grade. | A/V and subtitle regression suite. |
| G17 Delivery and publishing | RM-8801–RM-8850 | Platform presets, manifests, credits, and approved publishing packages are generated. | Delivery package acceptance report. |
| G18 Compliance and licensing | RM-8851–RM-8900 | Asset licenses, attributions, privacy, and distribution rules are enforceable. | License audit and credits manifest. |
| G19 Pipeline automation | RM-8901–RM-8950 | CLI, MCP, CI, webhooks, and scheduled jobs automate the production pipeline. | Automation acceptance scenario. |
| G20 Production acceptance | RM-8951–RM-9000 | A complete 3D production runs from source to verified delivery. | Signed production manifest bundle. |
