//! Plan 2 WS16 (RM-1751..1800) remaining items: pipeline,
//! distributed rendering and collaboration.
//!
//! Four WS16 items were counted in Phase G (RM-1754
//! leases, RM-1764 cancellation, RM-1792 review packages,
//! RM-1795 pipeline tests) and are not rewritten here.
//! The other 46 items were partial (24) or model/docs
//! (22) in `docs/mega/g-gh-evidence.md`; this module
//! writes the missing concrete logic for each: dead-letter
//! and visibility law, heartbeat/capacity admission,
//! classified retries, idempotent commits, artifact
//! backends with an in-memory byte store, content cache,
//! DAG execution waves, resource matching, GPU pool
//! metadata, quotas, progress/log streams, cost ledger,
//! tenant isolation matrix, secret injection + leak scan,
//! sandbox allowlists, reconciliation repair, dedupe,
//! checkpoint resume, autoscale actuator plan, SLO judge,
//! audit completeness, webhook delivery schedule, HTTP
//! router model, MCP tool schemas, anchored review,
//! presence/locks, diff/merge/branches/snapshots/history/
//! restore, share links (SHA-256, replacing the FNV model),
//! notifications, an in-memory chaos harness, operator
//! runbook, dashboard snapshot, acceptance script and
//! delivery-semantics table.
//!
//! Pure logic, injected time, no I/O/network/process.
//! Hosted transport, object-storage clients, OS sandbox
//! enforcement and realtime collaboration stay named gaps
//! per item in `WS16_ITEMS`. Not wired into `lib.rs` yet.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ws16Error {
    Invalid(String),
    Blocked(Vec<String>),
    UnsupportedExecution(String),
}

impl Ws16Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "ws16.invalid",
            Self::Blocked(_) => "ws16.blocked",
            Self::UnsupportedExecution(_) => "ws16.unsupported_execution",
        }
    }
}

pub type Ws16Result<T> = Result<T, Ws16Error>;

fn invalid(message: impl Into<String>) -> Ws16Error {
    Ws16Error::Invalid(message.into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ------------------------------------------------------------ catalog

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Partial,
    Model,
    Blocked,
}

impl ItemStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Partial => "partial",
            Self::Model => "model",
            Self::Blocked => "blocked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ws16Item {
    pub id: u32,
    pub status: ItemStatus,
    pub evidence: &'static str,
    pub gap: &'static str,
}

/// The 46 WS16 items not counted in Phase G.
pub const WS16_ITEMS: &[Ws16Item] = &[
    Ws16Item {
        id: 1751,
        status: ItemStatus::Partial,
        evidence: "JobRecord::validate",
        gap: "durable store adoption in live coordinator",
    },
    Ws16Item {
        id: 1752,
        status: ItemStatus::Partial,
        evidence: "DeadLetterPolicy + visibility_deadline + fair_pick",
        gap: "persistent queue transport",
    },
    Ws16Item {
        id: 1753,
        status: ItemStatus::Partial,
        evidence: "WorkerRecord::admit + heartbeat_stale",
        gap: "registration transport",
    },
    Ws16Item {
        id: 1755,
        status: ItemStatus::Partial,
        evidence: "classify_failure + backoff_schedule",
        gap: "wire into live retry loop",
    },
    Ws16Item {
        id: 1756,
        status: ItemStatus::Partial,
        evidence: "CommitStore::commit",
        gap: "artifact store adoption",
    },
    Ws16Item {
        id: 1757,
        status: ItemStatus::Model,
        evidence: "MemoryBackend + backend_address",
        gap: "network/object-storage clients (external)",
    },
    Ws16Item {
        id: 1758,
        status: ItemStatus::Model,
        evidence: "ContentCache",
        gap: "persisted cache index",
    },
    Ws16Item {
        id: 1759,
        status: ItemStatus::Model,
        evidence: "execution_waves",
        gap: "wire waves into queue execution",
    },
    Ws16Item {
        id: 1760,
        status: ItemStatus::Model,
        evidence: "match_worker",
        gap: "live fleet matching",
    },
    Ws16Item {
        id: 1761,
        status: ItemStatus::Model,
        evidence: "GpuPool::validate + benchmark_judge",
        gap: "device probing + measured benchmarks (hardware)",
    },
    Ws16Item {
        id: 1762,
        status: ItemStatus::Partial,
        evidence: "PriorityClass::weight",
        gap: "scheduler adoption",
    },
    Ws16Item {
        id: 1763,
        status: ItemStatus::Model,
        evidence: "QuotaBook::admit",
        gap: "hosted quota enforcement",
    },
    Ws16Item {
        id: 1765,
        status: ItemStatus::Partial,
        evidence: "ProgressStream::push",
        gap: "streaming transport",
    },
    Ws16Item {
        id: 1766,
        status: ItemStatus::Partial,
        evidence: "LogBook::query",
        gap: "central log service",
    },
    Ws16Item {
        id: 1767,
        status: ItemStatus::Model,
        evidence: "cost_estimate_ws16",
        gap: "caller-supplied rates only",
    },
    Ws16Item {
        id: 1768,
        status: ItemStatus::Model,
        evidence: "BudgetLedger",
        gap: "hosted budget enforcement",
    },
    Ws16Item {
        id: 1769,
        status: ItemStatus::Partial,
        evidence: "tenant_access_allowed",
        gap: "hosted multi-tenant service",
    },
    Ws16Item {
        id: 1770,
        status: ItemStatus::Partial,
        evidence: "secret_injection_plan + leak_scan",
        gap: "vault/resolver (external)",
    },
    Ws16Item {
        id: 1771,
        status: ItemStatus::Partial,
        evidence: "sandbox_check",
        gap: "OS sandbox enforcement",
    },
    Ws16Item {
        id: 1772,
        status: ItemStatus::Model,
        evidence: "reconciliation_repair_plan",
        gap: "live artifact scan inputs",
    },
    Ws16Item {
        id: 1773,
        status: ItemStatus::Partial,
        evidence: "work_fingerprint + DedupeBook",
        gap: "cross-job adoption in coordinator",
    },
    Ws16Item {
        id: 1774,
        status: ItemStatus::Partial,
        evidence: "checkpoint_resume_plan",
        gap: "live checkpoint store",
    },
    Ws16Item {
        id: 1775,
        status: ItemStatus::Partial,
        evidence: "autoscale_plan",
        gap: "actuator (external infrastructure)",
    },
    Ws16Item {
        id: 1776,
        status: ItemStatus::Model,
        evidence: "slo_judge",
        gap: "metrics exporter",
    },
    Ws16Item {
        id: 1777,
        status: ItemStatus::Model,
        evidence: "audit_completeness",
        gap: "host audit emission",
    },
    Ws16Item {
        id: 1778,
        status: ItemStatus::Partial,
        evidence: "webhook_delivery_schedule + replay_window_ok",
        gap: "HTTP delivery sender",
    },
    Ws16Item {
        id: 1779,
        status: ItemStatus::Model,
        evidence: "route_http",
        gap: "HTTP server",
    },
    Ws16Item {
        id: 1780,
        status: ItemStatus::Partial,
        evidence: "mcp_job_tools",
        gap: "MCP registry wiring for new tools",
    },
    Ws16Item {
        id: 1781,
        status: ItemStatus::Partial,
        evidence: "AnchoredComment::validate",
        gap: "unify with live comments store",
    },
    Ws16Item {
        id: 1782,
        status: ItemStatus::Partial,
        evidence: "FrameAnnotation::validate",
        gap: "editor annotation surface",
    },
    Ws16Item {
        id: 1783,
        status: ItemStatus::Partial,
        evidence: "ApprovalBook",
        gap: "live approval adoption",
    },
    Ws16Item {
        id: 1784,
        status: ItemStatus::Model,
        evidence: "PresenceBook",
        gap: "realtime transport",
    },
    Ws16Item {
        id: 1785,
        status: ItemStatus::Partial,
        evidence: "LockBook",
        gap: "multi-process lock service",
    },
    Ws16Item {
        id: 1786,
        status: ItemStatus::Model,
        evidence: "semantic_diff",
        gap: "project-format adapter",
    },
    Ws16Item {
        id: 1787,
        status: ItemStatus::Model,
        evidence: "merge_entities",
        gap: "project-format adapter",
    },
    Ws16Item {
        id: 1788,
        status: ItemStatus::Model,
        evidence: "BranchBook",
        gap: "persisted branch store",
    },
    Ws16Item {
        id: 1789,
        status: ItemStatus::Partial,
        evidence: "Snapshot::verify (SHA-256)",
        gap: "snapshot writer",
    },
    Ws16Item {
        id: 1790,
        status: ItemStatus::Model,
        evidence: "HistoryBook::between",
        gap: "live history emission",
    },
    Ws16Item {
        id: 1791,
        status: ItemStatus::Model,
        evidence: "selective_restore",
        gap: "project-format adapter",
    },
    Ws16Item {
        id: 1793,
        status: ItemStatus::Model,
        evidence: "ShareLink (SHA-256 token hash)",
        gap: "hosted share service",
    },
    Ws16Item {
        id: 1794,
        status: ItemStatus::Partial,
        evidence: "NotificationBook::fanout",
        gap: "email/push transport (external)",
    },
    Ws16Item {
        id: 1796,
        status: ItemStatus::Model,
        evidence: "run_chaos_scenario",
        gap: "chaos against real processes",
    },
    Ws16Item {
        id: 1797,
        status: ItemStatus::Partial,
        evidence: "operator_runbook",
        gap: "prose docs page expansion",
    },
    Ws16Item {
        id: 1798,
        status: ItemStatus::Model,
        evidence: "dashboard_snapshot",
        gap: "dashboard UI",
    },
    Ws16Item {
        id: 1799,
        status: ItemStatus::Model,
        evidence: "acceptance_production_script",
        gap: "end-to-end multi-user execution",
    },
    Ws16Item {
        id: 1800,
        status: ItemStatus::Partial,
        evidence: "semantics_table",
        gap: "standalone semantics docs page",
    },
];

/// RM-1754, RM-1764, RM-1792, RM-1795 counted in Phase G.
pub const WS16_COUNTED_PRIOR: [u32; 4] = [1754, 1764, 1792, 1795];

// ------------------------------------------- RM-1751 durable job model

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind16 {
    Scene,
    Script,
    Rig,
    Render,
    Export,
    Analysis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRecord {
    pub id: String,
    pub kind: JobKind16,
    pub tenant: String,
    pub units: u64,
    pub input_digest: String,
    pub created_s: u64,
}

impl JobRecord {
    pub fn validate(&self) -> Ws16Result<()> {
        if self.id.trim().is_empty() || self.tenant.trim().is_empty() {
            return Err(invalid("job id and tenant are required"));
        }
        if self.units == 0 {
            return Err(invalid("job units must be positive"));
        }
        if self.input_digest.len() != 64
            || !self.input_digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(invalid("input_digest must be a SHA-256 hex digest"));
        }
        Ok(())
    }
}

// ------------------------------- RM-1752 queue: visibility, DLQ, fair

/// Visibility timeout: a claimed job reappears after the
/// deadline unless acked or heartbeated.
pub fn visibility_deadline(claimed_s: u64, timeout_s: u64) -> u64 {
    claimed_s.saturating_add(timeout_s)
}

pub fn visibility_expired(now_s: u64, deadline_s: u64) -> bool {
    now_s >= deadline_s
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadLetterPolicy {
    pub max_attempts: u32,
    pub poison_after_same_error: u32,
}

impl DeadLetterPolicy {
    /// Dead-letter when attempts are exhausted or the same
    /// failure repeats (poison message), whichever is first.
    pub fn should_dead_letter(&self, attempts: u32, same_error_count: u32) -> bool {
        attempts >= self.max_attempts || same_error_count >= self.poison_after_same_error
    }
}

/// Fair pick: among tenants with queued work, choose the
/// one with the fewest running jobs (ties: name order).
pub fn fair_pick<'a>(
    queued_tenants: &[&'a str],
    running: &BTreeMap<String, u64>,
) -> Option<&'a str> {
    queued_tenants
        .iter()
        .min_by(|a, b| {
            let ra = running.get(**a).copied().unwrap_or(0);
            let rb = running.get(**b).copied().unwrap_or(0);
            ra.cmp(&rb).then_with(|| a.cmp(b))
        })
        .copied()
}

// ----------------------------- RM-1753 worker registry / RM-1761 pools

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerRecord {
    pub id: String,
    pub version: (u32, u32),
    pub capabilities: Vec<String>,
    pub capacity: u32,
    pub running: u32,
    pub last_heartbeat_s: u64,
    pub draining: bool,
}

impl WorkerRecord {
    pub fn heartbeat_stale(&self, now_s: u64, stale_after_s: u64) -> bool {
        now_s.saturating_sub(self.last_heartbeat_s) > stale_after_s
    }

    /// Admission: version floor, capability present, free
    /// capacity, fresh heartbeat, not draining.
    pub fn admit(&self, now_s: u64, min_version: (u32, u32), capability: &str) -> Ws16Result<()> {
        let mut blockers = Vec::new();
        if self.version < min_version {
            blockers.push(format!("worker {} version too old", self.id));
        }
        if !self.capabilities.iter().any(|c| c == capability) {
            blockers.push(format!("worker {} lacks {capability}", self.id));
        }
        if self.running >= self.capacity {
            blockers.push(format!("worker {} at capacity", self.id));
        }
        if self.heartbeat_stale(now_s, 30) {
            blockers.push(format!("worker {} heartbeat stale", self.id));
        }
        if self.draining {
            blockers.push(format!("worker {} draining", self.id));
        }
        if blockers.is_empty() {
            Ok(())
        } else {
            Err(Ws16Error::Blocked(blockers))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuPool {
    pub name: String,
    pub device: String,
    pub driver: String,
    pub workers: u32,
    pub benchmark_ms_per_frame: Option<u64>,
}

impl GpuPool {
    pub fn validate(&self) -> Ws16Result<()> {
        if self.name.trim().is_empty()
            || self.device.trim().is_empty()
            || self.driver.trim().is_empty()
            || self.workers == 0
        {
            return Err(invalid("gpu pool needs name, device, driver, workers"));
        }
        Ok(())
    }
}

/// Benchmark numbers count only with measured provenance;
/// a missing benchmark is labelled, never invented.
pub fn benchmark_judge(pool: &GpuPool, measured_on_hardware: bool) -> Ws16Result<u64> {
    match (pool.benchmark_ms_per_frame, measured_on_hardware) {
        (Some(ms), true) => Ok(ms),
        (Some(_), false) => Err(invalid(
            "benchmark without hardware provenance cannot be claimed",
        )),
        (None, _) => Err(invalid("gpu pool has no benchmark record")),
    }
}

// ------------------------------------------------- RM-1755 retries

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass {
    Transient,
    Permanent,
    Poison,
    Budget,
}

pub fn classify_failure(code: &str) -> FailureClass {
    if code.contains("budget") {
        FailureClass::Budget
    } else if code.contains("poison") || code.contains("corrupt") {
        FailureClass::Poison
    } else if code.contains("invalid") || code.contains("unsupported") {
        FailureClass::Permanent
    } else {
        FailureClass::Transient
    }
}

/// Bounded exponential backoff with deterministic jitter
/// from the job id hash; permanent/poison/budget failures
/// do not retry.
pub fn backoff_schedule(job_id: &str, class: FailureClass, max_attempts: u32) -> Vec<u64> {
    if class != FailureClass::Transient {
        return Vec::new();
    }
    let seed = u64::from_str_radix(&sha256_hex(job_id.as_bytes())[..8], 16).unwrap_or(0);
    (0..max_attempts)
        .map(|attempt| {
            let base = 1u64 << attempt.min(10);
            base + (seed >> (attempt % 8)) % base.max(1)
        })
        .collect()
}

// --------------------------------------- RM-1756 idempotent commits

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    pub key: String,
    pub digest: String,
    pub duplicate: bool,
}

/// Exactly-once commit by (job, task, digest): a repeat
/// commit returns the original receipt as duplicate; the
/// same job/task with a different digest is a conflict.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitStore {
    commits: BTreeMap<String, String>, // "job|task" -> digest
}

impl CommitStore {
    pub fn commit(&mut self, job: &str, task: &str, digest: &str) -> Ws16Result<CommitReceipt> {
        let key = format!("{job}|{task}");
        match self.commits.get(&key) {
            Some(existing) if existing == digest => Ok(CommitReceipt {
                key,
                digest: digest.to_string(),
                duplicate: true,
            }),
            Some(existing) => Err(Ws16Error::Blocked(vec![format!(
                "commit conflict for {key}: {existing} != {digest}"
            )])),
            None => {
                self.commits.insert(key.clone(), digest.to_string());
                Ok(CommitReceipt {
                    key,
                    digest: digest.to_string(),
                    duplicate: false,
                })
            }
        }
    }

    pub fn len(&self) -> usize {
        self.commits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }
}

// ----------------------------------------- RM-1757 artifact backends

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    Local,
    Network,
    ObjectStorage,
}

/// Addressing for every backend; byte movement is real
/// only for the in-memory backend in this slice.
pub fn backend_address(kind: BackendKind, tenant: &str, digest: &str) -> String {
    match kind {
        BackendKind::Local => format!("file:///artifacts/{tenant}/{digest}"),
        BackendKind::Network => format!("https://artifacts.invalid/{tenant}/{digest}"),
        BackendKind::ObjectStorage => format!("s3://artifacts/{tenant}/{digest}"),
    }
}

pub fn backend_execution(kind: BackendKind) -> Ws16Result<()> {
    match kind {
        BackendKind::Local => Ok(()),
        BackendKind::Network | BackendKind::ObjectStorage => Err(Ws16Error::UnsupportedExecution(
            format!("{kind:?} backend client not built; addressing only"),
        )),
    }
}

/// Content-addressed in-memory byte store with digest
/// verification on read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryBackend {
    objects: BTreeMap<String, Vec<u8>>,
}

impl MemoryBackend {
    pub fn put(&mut self, bytes: &[u8]) -> String {
        let digest = sha256_hex(bytes);
        self.objects
            .entry(digest.clone())
            .or_insert_with(|| bytes.to_vec());
        digest
    }

    pub fn get_verified(&self, digest: &str) -> Ws16Result<&[u8]> {
        let bytes = self
            .objects
            .get(digest)
            .ok_or_else(|| invalid(format!("artifact {digest} missing")))?;
        if sha256_hex(bytes) != digest {
            return Err(Ws16Error::Blocked(vec![format!(
                "artifact {digest} corrupt"
            )]));
        }
        Ok(bytes)
    }
}

// ------------------------------------------ RM-1758 content cache

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheKind {
    Frame,
    Rig,
    Animation,
    Simulation,
    Preview,
}

impl CacheKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Frame => "frame",
            Self::Rig => "rig",
            Self::Animation => "animation",
            Self::Simulation => "simulation",
            Self::Preview => "preview",
        }
    }
}

pub fn cache_key(kind: CacheKind, input_digest: &str, params_digest: &str) -> String {
    sha256_hex(format!("{}|{input_digest}|{params_digest}", kind.as_str()).as_bytes())
}

/// Bounded LRU content cache keyed by `cache_key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentCache {
    pub capacity: usize,
    entries: Vec<(String, u64)>, // oldest first
}

impl ContentCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: Vec::new(),
        }
    }

    pub fn put(&mut self, key: &str, bytes: u64) -> Vec<String> {
        self.entries.retain(|(k, _)| k != key);
        self.entries.push((key.to_string(), bytes));
        let mut evicted = Vec::new();
        while self.entries.len() > self.capacity {
            evicted.push(self.entries.remove(0).0);
        }
        evicted
    }

    pub fn get(&mut self, key: &str) -> Option<u64> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        let entry = self.entries.remove(pos);
        let bytes = entry.1;
        self.entries.push(entry);
        Some(bytes)
    }
}

// ------------------------------------ RM-1759 dependency scheduling

/// Execution waves for a dependency DAG (import ->
/// simulation -> render -> audio -> encode shape): each
/// wave's tasks depend only on earlier waves. Cycles and
/// unknown dependencies are refused.
pub fn execution_waves(deps: &BTreeMap<String, Vec<String>>) -> Ws16Result<Vec<Vec<String>>> {
    for (task, needs) in deps {
        for need in needs {
            if !deps.contains_key(need) {
                return Err(invalid(format!("task {task} depends on unknown {need}")));
            }
        }
    }
    let mut done: Vec<String> = Vec::new();
    let mut waves = Vec::new();
    while done.len() < deps.len() {
        let mut wave: Vec<String> = deps
            .keys()
            .filter(|task| !done.contains(task))
            .filter(|task| deps[*task].iter().all(|need| done.contains(need)))
            .cloned()
            .collect();
        if wave.is_empty() {
            return Err(Ws16Error::Blocked(vec![
                "dependency cycle detected".to_string()
            ]));
        }
        wave.sort();
        done.extend(wave.iter().cloned());
        waves.push(wave);
    }
    Ok(waves)
}

// -------------------------------------- RM-1760 resource matching

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceNeed {
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub gpu: bool,
    pub codec: Option<String>,
    pub allow_software_fallback: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerResources {
    pub id: String,
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub gpu: bool,
    pub codecs: Vec<String>,
}

/// Match score, or the reasons a worker cannot take the
/// job. Software fallback is explicit and scored lower.
pub fn match_worker(need: &ResourceNeed, worker: &WorkerResources) -> Result<u32, Vec<String>> {
    let mut reasons = Vec::new();
    if worker.cpu_cores < need.cpu_cores {
        reasons.push("cpu".to_string());
    }
    if worker.memory_mb < need.memory_mb {
        reasons.push("memory".to_string());
    }
    let mut score = 100u32;
    if need.gpu && !worker.gpu {
        if need.allow_software_fallback {
            score = 40; // labelled software fallback
        } else {
            reasons.push("gpu".to_string());
        }
    }
    if let Some(codec) = &need.codec {
        if !worker.codecs.iter().any(|c| c == codec) {
            reasons.push(format!("codec {codec}"));
        }
    }
    if reasons.is_empty() {
        Ok(score)
    } else {
        Err(reasons)
    }
}

// --------------------------------- RM-1762 priority / RM-1763 quotas

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PriorityClass {
    Batch,
    Review,
    Interactive,
}

impl PriorityClass {
    pub fn weight(self) -> u32 {
        match self {
            Self::Interactive => 8,
            Self::Review => 3,
            Self::Batch => 1,
        }
    }
}

/// Concurrency quotas per project, user and worker pool.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuotaBook {
    pub per_project: u32,
    pub per_user: u32,
    pub per_pool: u32,
    running: BTreeMap<String, u32>,
}

impl QuotaBook {
    pub fn new(per_project: u32, per_user: u32, per_pool: u32) -> Self {
        Self {
            per_project,
            per_user,
            per_pool,
            running: BTreeMap::new(),
        }
    }

    pub fn admit(&mut self, project: &str, user: &str, pool: &str) -> Ws16Result<()> {
        for (kind, name, limit) in [
            ("project", project, self.per_project),
            ("user", user, self.per_user),
            ("pool", pool, self.per_pool),
        ] {
            let key = format!("{kind}:{name}");
            if self.running.get(&key).copied().unwrap_or(0) >= limit {
                return Err(Ws16Error::Blocked(vec![format!(
                    "{kind} {name} quota {limit} reached"
                )]));
            }
        }
        for (kind, name) in [("project", project), ("user", user), ("pool", pool)] {
            *self.running.entry(format!("{kind}:{name}")).or_insert(0) += 1;
        }
        Ok(())
    }

    pub fn release(&mut self, project: &str, user: &str, pool: &str) {
        for (kind, name) in [("project", project), ("user", user), ("pool", pool)] {
            if let Some(count) = self.running.get_mut(&format!("{kind}:{name}")) {
                *count = count.saturating_sub(1);
            }
        }
    }
}

// --------------------------------- RM-1765 progress / RM-1766 logs

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressEvent {
    pub seq: u64,
    pub state: &'static str,
    pub done_units: u64,
    pub total_units: u64,
}

impl ProgressEvent {
    pub fn remaining_units(&self) -> u64 {
        self.total_units.saturating_sub(self.done_units)
    }
}

/// Monotonic progress stream: sequence and done units
/// never go backwards.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressStream {
    pub events: Vec<ProgressEvent>,
}

impl ProgressStream {
    pub fn push(
        &mut self,
        state: &'static str,
        done_units: u64,
        total_units: u64,
    ) -> Ws16Result<u64> {
        if done_units > total_units {
            return Err(invalid("done units exceed total"));
        }
        if let Some(last) = self.events.last() {
            if done_units < last.done_units {
                return Err(invalid("progress went backwards"));
            }
        }
        let seq = self.events.len() as u64 + 1;
        self.events.push(ProgressEvent {
            seq,
            state,
            done_units,
            total_units,
        });
        Ok(seq)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub job: String,
    pub chunk: Option<String>,
    pub level: &'static str,
    pub message: String,
}

/// Bounded attributed log book with job/chunk query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogBook {
    pub capacity: usize,
    lines: Vec<LogLine>,
}

impl LogBook {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            lines: Vec::new(),
        }
    }

    pub fn push(&mut self, line: LogLine) {
        self.lines.push(line);
        while self.lines.len() > self.capacity {
            self.lines.remove(0);
        }
    }

    pub fn query(&self, job: &str, chunk: Option<&str>) -> Vec<&LogLine> {
        self.lines
            .iter()
            .filter(|l| l.job == job && (chunk.is_none() || l.chunk.as_deref() == chunk))
            .collect()
    }
}

// ------------------------------- RM-1767 cost / RM-1768 budget caps

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateCard {
    pub cpu_milli_per_s: u64,
    pub gpu_milli_per_s: u64,
    pub storage_milli_per_gb: u64,
    pub egress_milli_per_gb: u64,
}

pub fn cost_estimate_ws16(
    rates: &RateCard,
    cpu_s: u64,
    gpu_s: u64,
    storage_gb: u64,
    egress_gb: u64,
) -> u64 {
    cpu_s.saturating_mul(rates.cpu_milli_per_s)
        + gpu_s.saturating_mul(rates.gpu_milli_per_s)
        + storage_gb.saturating_mul(rates.storage_milli_per_gb)
        + egress_gb.saturating_mul(rates.egress_milli_per_gb)
}

/// Budget ledger: reserve -> settle/release, warn at 80%,
/// hard stop at the cap. Reservations cannot overcommit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetLedger {
    pub cap_milli: u64,
    pub reserved_milli: u64,
    pub spent_milli: u64,
}

impl BudgetLedger {
    pub fn new(cap_milli: u64) -> Self {
        Self {
            cap_milli,
            reserved_milli: 0,
            spent_milli: 0,
        }
    }

    pub fn reserve(&mut self, amount_milli: u64) -> Ws16Result<bool> {
        let committed = self.reserved_milli + self.spent_milli;
        if committed.saturating_add(amount_milli) > self.cap_milli {
            return Err(Ws16Error::Blocked(vec!["budget cap hard stop".to_string()]));
        }
        self.reserved_milli += amount_milli;
        let warn = (self.reserved_milli + self.spent_milli) * 100 >= self.cap_milli * 80;
        Ok(warn)
    }

    pub fn settle(&mut self, reserved_milli: u64, actual_milli: u64) {
        self.reserved_milli = self.reserved_milli.saturating_sub(reserved_milli);
        self.spent_milli += actual_milli;
    }

    pub fn release(&mut self, reserved_milli: u64) {
        self.reserved_milli = self.reserved_milli.saturating_sub(reserved_milli);
    }
}

// ------------------------------------------ RM-1769 tenant isolation

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantResource {
    Project,
    Artifact,
    Cache,
    Log,
}

/// Isolation matrix: a tenant may touch only its own
/// projects, artifacts, caches and logs. Cross-tenant
/// access is denied for every resource kind.
pub fn tenant_access_allowed(
    actor_tenant: &str,
    owner_tenant: &str,
    _resource: TenantResource,
) -> bool {
    !actor_tenant.is_empty() && actor_tenant == owner_tenant
}

// --------------------------- RM-1770 secrets / RM-1771 sandboxing

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretInjection {
    pub env_name: String,
    pub secret_ref: String,
}

/// Injection plan carries references and env names only,
/// never secret values.
pub fn secret_injection_plan(scope: &str, refs: &[&str]) -> Ws16Result<Vec<SecretInjection>> {
    let mut plan = Vec::new();
    for secret_ref in refs {
        if !secret_ref.starts_with(&format!("secret://{scope}/")) {
            return Err(Ws16Error::Blocked(vec![format!(
                "secret {secret_ref} outside scope {scope}"
            )]));
        }
        let name = secret_ref
            .rsplit('/')
            .next()
            .unwrap_or("secret")
            .to_uppercase()
            .replace('-', "_");
        plan.push(SecretInjection {
            env_name: format!("RM_SECRET_{name}"),
            secret_ref: secret_ref.to_string(),
        });
    }
    Ok(plan)
}

/// Leak scan: named secret values must not appear in a
/// manifest or log text.
pub fn leak_scan(text: &str, secret_values: &[&str]) -> Vec<String> {
    secret_values
        .iter()
        .filter(|value| !value.is_empty() && text.contains(**value))
        .map(|value| format!("secret value leaked ({} chars)", value.len()))
        .collect()
}

/// Sandbox judge: command and paths must be allowlisted;
/// traversal is refused. Policy only, no OS enforcement.
pub fn sandbox_check(
    allowed_commands: &[&str],
    allowed_roots: &[&str],
    command: &str,
    paths: &[&str],
) -> Ws16Result<()> {
    if !allowed_commands.contains(&command) {
        return Err(Ws16Error::Blocked(vec![format!(
            "command {command} not allowlisted"
        )]));
    }
    for path in paths {
        if path.split('/').any(|part| part == "..") {
            return Err(invalid(format!("path {path:?} traversal refused")));
        }
        if !allowed_roots
            .iter()
            .any(|root| path == root || path.starts_with(&format!("{root}/")))
        {
            return Err(Ws16Error::Blocked(vec![format!(
                "path {path:?} outside sandbox roots"
            )]));
        }
    }
    Ok(())
}

// -------------------------------------- RM-1772 reconciliation

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactState {
    Verified,
    Missing,
    Corrupt,
    Duplicate,
    Orphaned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairAction {
    pub digest: String,
    pub action: &'static str,
}

/// Repair plan: missing/corrupt re-render, duplicates
/// dedupe to one, orphans quarantine (never auto-delete).
pub fn reconciliation_repair_plan(scan: &[(String, ArtifactState)]) -> Vec<RepairAction> {
    scan.iter()
        .filter_map(|(digest, state)| {
            let action = match state {
                ArtifactState::Verified => return None,
                ArtifactState::Missing | ArtifactState::Corrupt => "re-render",
                ArtifactState::Duplicate => "dedupe",
                ArtifactState::Orphaned => "quarantine",
            };
            Some(RepairAction {
                digest: digest.clone(),
                action,
            })
        })
        .collect()
}

// ------------------------------------------ RM-1773 dedupe work

pub fn work_fingerprint(kind: &str, input_digest: &str, params_digest: &str) -> String {
    sha256_hex(format!("{kind}|{input_digest}|{params_digest}").as_bytes())
}

/// Identical work across jobs maps to the first job.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DedupeBook {
    seen: BTreeMap<String, String>, // fingerprint -> job
}

impl DedupeBook {
    /// Returns the original job when this work is a dupe.
    pub fn register(&mut self, fingerprint: &str, job: &str) -> Option<String> {
        match self.seen.get(fingerprint) {
            Some(original) => Some(original.clone()),
            None => {
                self.seen.insert(fingerprint.to_string(), job.to_string());
                None
            }
        }
    }
}

// ------------------------------------- RM-1774 checkpoint resume

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointUnit {
    pub unit: String,
    pub digest: String,
    pub verified: bool,
}

/// Resume plan reuses only verified checkpoint units;
/// everything else is scheduled again.
pub fn checkpoint_resume_plan(
    units: &[CheckpointUnit],
    expected_digests: &BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let mut reuse = Vec::new();
    let mut redo = Vec::new();
    for unit in units {
        let digest_ok = expected_digests.get(&unit.unit) == Some(&unit.digest);
        if unit.verified && digest_ok {
            reuse.push(unit.unit.clone());
        } else {
            redo.push(unit.unit.clone());
        }
    }
    (reuse, redo)
}

// ----------------------------------------- RM-1775 autoscaling

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoscalePlan {
    pub current_workers: u32,
    pub target_workers: u32,
    pub actions: Vec<String>,
    /// Actuator is external infrastructure.
    pub actuator_blocked: bool,
}

/// Scale decision from queue depth and projected
/// completion, clamped, with cooldown respected.
pub fn autoscale_plan(
    queue_depth: u64,
    current_workers: u32,
    min_workers: u32,
    max_workers: u32,
    seconds_since_last_scale: u64,
    cooldown_s: u64,
) -> AutoscalePlan {
    let desired = ((queue_depth / 10) as u32)
        .max(min_workers)
        .min(max_workers);
    let target = if seconds_since_last_scale < cooldown_s {
        current_workers
    } else {
        desired
    };
    let actions = if target > current_workers {
        vec![format!("start {} workers", target - current_workers)]
    } else if target < current_workers {
        vec![format!("drain {} workers", current_workers - target)]
    } else {
        Vec::new()
    };
    AutoscalePlan {
        current_workers,
        target_workers: target,
        actions,
        actuator_blocked: true,
    }
}

// ------------------------------- RM-1776 observability / SLO judge

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SloReport {
    pub latency_p95_ms: u64,
    pub throughput_per_min: u64,
    pub retry_rate_milli: u64,
    pub integrity_failures: u64,
    pub pass: bool,
    pub breaches: Vec<String>,
}

pub fn slo_judge(
    latency_p95_ms: u64,
    throughput_per_min: u64,
    retries: u64,
    attempts: u64,
    integrity_failures: u64,
) -> SloReport {
    let retry_rate_milli = if attempts == 0 {
        0
    } else {
        retries * 1000 / attempts
    };
    let mut breaches = Vec::new();
    if latency_p95_ms > 60_000 {
        breaches.push("latency p95 over 60s".to_string());
    }
    if retry_rate_milli > 100 {
        breaches.push("retry rate over 10%".to_string());
    }
    if integrity_failures > 0 {
        breaches.push("integrity failures present".to_string());
    }
    SloReport {
        latency_p95_ms,
        throughput_per_min,
        retry_rate_milli,
        integrity_failures,
        pass: breaches.is_empty(),
        breaches,
    }
}

// ------------------------------------------- RM-1777 audit events

pub const REQUIRED_AUDIT_KINDS: [&str; 5] = [
    "submission",
    "approval",
    "cancellation",
    "access",
    "deletion",
];

/// Missing required audit kinds for a job lifecycle.
pub fn audit_completeness(recorded_kinds: &[&str]) -> Vec<&'static str> {
    REQUIRED_AUDIT_KINDS
        .iter()
        .filter(|kind| !recorded_kinds.contains(kind))
        .copied()
        .collect()
}

// ------------------------------------------ RM-1778 signed webhooks

/// Delivery retry schedule (seconds after first attempt);
/// bounded, then dead-letter.
pub fn webhook_delivery_schedule(max_attempts: u32) -> Vec<u64> {
    (0..max_attempts.min(6))
        .map(|attempt| 30u64 << attempt)
        .collect()
}

/// Replay protection: timestamps outside the window or
/// nonces seen before are refused.
pub fn replay_window_ok(
    now_s: u64,
    event_s: u64,
    window_s: u64,
    nonce: &str,
    seen_nonces: &[&str],
) -> bool {
    now_s.abs_diff(event_s) <= window_s && !seen_nonces.contains(&nonce)
}

// --------------------------------------------- RM-1779 HTTP API

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRoute {
    pub handler: &'static str,
    pub job_id: Option<String>,
}

/// Router model for the jobs API; the server itself is
/// not built in this slice.
pub fn route_http(method: &str, path: &str) -> Ws16Result<HttpRoute> {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match (method, parts.as_slice()) {
        ("POST", ["v1", "jobs"]) => Ok(HttpRoute {
            handler: "jobs.submit",
            job_id: None,
        }),
        ("GET", ["v1", "jobs", id]) => Ok(HttpRoute {
            handler: "jobs.status",
            job_id: Some(id.to_string()),
        }),
        ("POST", ["v1", "jobs", id, "cancel"]) => Ok(HttpRoute {
            handler: "jobs.cancel",
            job_id: Some(id.to_string()),
        }),
        ("GET", ["v1", "jobs", id, "artifacts"]) => Ok(HttpRoute {
            handler: "jobs.artifacts",
            job_id: Some(id.to_string()),
        }),
        _ => Err(invalid(format!("no route for {method} {path}"))),
    }
}

/// Stable HTTP error shape.
pub fn http_error_body(code: &str, message: &str) -> String {
    format!("{{\"error\":{{\"code\":\"{code}\",\"message\":\"{message}\"}}}}")
}

// --------------------------------------------- RM-1780 MCP tools

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpJobTool {
    pub name: &'static str,
    pub input_fields: Vec<&'static str>,
    pub approval_required: bool,
}

pub fn mcp_job_tools() -> Vec<McpJobTool> {
    vec![
        McpJobTool {
            name: "pipeline_job_submit",
            input_fields: vec!["kind", "units", "input_digest"],
            approval_required: false,
        },
        McpJobTool {
            name: "pipeline_job_status",
            input_fields: vec!["job_id"],
            approval_required: false,
        },
        McpJobTool {
            name: "pipeline_job_cancel",
            input_fields: vec!["job_id"],
            approval_required: true,
        },
        McpJobTool {
            name: "pipeline_job_artifacts",
            input_fields: vec!["job_id"],
            approval_required: false,
        },
    ]
}

// --------------------------- RM-1781/1782 anchored review notes

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorKind {
    Entity,
    Frame,
    Shot,
    Rig,
    Script,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchoredComment {
    pub anchor: AnchorKind,
    pub anchor_id: String,
    pub author: String,
    pub body: String,
    pub mentions: Vec<String>,
}

impl AnchoredComment {
    pub fn validate(&self) -> Ws16Result<()> {
        if self.anchor_id.trim().is_empty()
            || self.author.trim().is_empty()
            || self.body.trim().is_empty()
        {
            return Err(invalid("anchored comment needs anchor, author, body"));
        }
        if self.mentions.iter().any(|m| !m.starts_with('@')) {
            return Err(invalid("mentions must start with @"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameAnnotation {
    pub frame: u64,
    pub fps_num: u32,
    pub fps_den: u32,
    pub camera: String,
    pub note: String,
}

impl FrameAnnotation {
    pub fn validate(&self) -> Ws16Result<()> {
        if self.fps_num == 0 || self.fps_den == 0 || self.camera.trim().is_empty() {
            return Err(invalid("annotation needs fps and camera metadata"));
        }
        Ok(())
    }

    /// Frame-accurate timecode HH:MM:SS:FF.
    pub fn timecode(&self) -> String {
        let fps = (u64::from(self.fps_num) / u64::from(self.fps_den)).max(1);
        let seconds = self.frame / fps;
        let frames = self.frame % fps;
        format!(
            "{:02}:{:02}:{:02}:{:02}",
            seconds / 3600,
            (seconds / 60) % 60,
            seconds % 60,
            frames
        )
    }
}

// ------------------------------------------ RM-1783 approvals

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalTarget {
    Shot,
    Scene,
    FinalDelivery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalBook {
    pub target: ApprovalTarget,
    pub revision: u64,
    pub required: u32,
    approvals: Vec<(String, u64)>, // approver, revision approved
}

impl ApprovalBook {
    pub fn new(target: ApprovalTarget, revision: u64, required: u32) -> Self {
        Self {
            target,
            revision,
            required: required.max(1),
            approvals: Vec::new(),
        }
    }

    /// Approvals bind to a revision; a new revision makes
    /// prior approvals stale, never silently carried over.
    pub fn approve(&mut self, approver: &str, revision: u64) -> Ws16Result<bool> {
        if revision != self.revision {
            return Err(invalid(format!(
                "approval for stale revision {revision}, current {}",
                self.revision
            )));
        }
        if !self.approvals.iter().any(|(a, _)| a == approver) {
            self.approvals.push((approver.to_string(), revision));
        }
        Ok(self.is_approved())
    }

    pub fn is_approved(&self) -> bool {
        self.approvals
            .iter()
            .filter(|(_, revision)| *revision == self.revision)
            .count() as u32
            >= self.required
    }

    pub fn advance_revision(&mut self) {
        self.revision += 1;
    }
}

// ------------------------------- RM-1784 presence / RM-1785 locks

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presence {
    pub actor: String,
    pub selection: Option<String>,
    pub task: Option<String>,
    pub last_seen_s: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PresenceBook {
    actors: BTreeMap<String, Presence>,
}

impl PresenceBook {
    pub fn heartbeat(&mut self, presence: Presence) {
        self.actors.insert(presence.actor.clone(), presence);
    }

    /// Actors seen within the freshness window.
    pub fn active(&self, now_s: u64, fresh_s: u64) -> Vec<&Presence> {
        self.actors
            .values()
            .filter(|p| now_s.saturating_sub(p.last_seen_s) <= fresh_s)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityLock {
    pub entity: String,
    pub holder: String,
    pub intent: String,
    pub expires_s: u64,
}

/// Exclusive entity locks with intent announcements;
/// expired locks may be stolen, live locks may not.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockBook {
    locks: BTreeMap<String, EntityLock>,
}

impl LockBook {
    pub fn acquire(
        &mut self,
        entity: &str,
        holder: &str,
        intent: &str,
        now_s: u64,
        ttl_s: u64,
    ) -> Ws16Result<()> {
        match self.locks.get(entity) {
            Some(existing) if existing.holder != holder && existing.expires_s > now_s => {
                return Err(Ws16Error::Blocked(vec![format!(
                    "{entity} locked by {} ({})",
                    existing.holder, existing.intent
                )]));
            }
            _ => {}
        }
        self.locks.insert(
            entity.to_string(),
            EntityLock {
                entity: entity.to_string(),
                holder: holder.to_string(),
                intent: intent.to_string(),
                expires_s: now_s.saturating_add(ttl_s),
            },
        );
        Ok(())
    }

    pub fn release(&mut self, entity: &str, holder: &str) -> bool {
        match self.locks.get(entity) {
            Some(lock) if lock.holder == holder => {
                self.locks.remove(entity);
                true
            }
            _ => false,
        }
    }
}

// --------------------- RM-1786/1787 diff + merge, RM-1791 restore

/// Semantic diff over entity fields, categorized.
pub fn semantic_diff(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> BTreeMap<String, &'static str> {
    let mut diff = BTreeMap::new();
    for (key, value) in before {
        match after.get(key) {
            None => {
                diff.insert(key.clone(), "removed");
            }
            Some(other) if other != value => {
                diff.insert(key.clone(), "changed");
            }
            _ => {}
        }
    }
    for key in after.keys() {
        if !before.contains_key(key) {
            diff.insert(key.clone(), "added");
        }
    }
    diff
}

/// Three-way merge with explicit conflicts; delete-vs-edit
/// is a conflict, never a silent delete.
pub fn merge_entities(
    base: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> (BTreeMap<String, String>, Vec<String>) {
    let mut merged = BTreeMap::new();
    let mut conflicts = Vec::new();
    let mut keys: Vec<&String> = base
        .keys()
        .chain(ours.keys())
        .chain(theirs.keys())
        .collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let (b, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let chosen = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(key.clone());
            o
        };
        if let Some(value) = chosen {
            merged.insert(key.clone(), value.clone());
        }
    }
    (merged, conflicts)
}

/// Selective restore: named entities (or one kind prefix)
/// come back from a snapshot, the rest stays current.
pub fn selective_restore(
    current: &BTreeMap<String, String>,
    snapshot: &BTreeMap<String, String>,
    entities: &[&str],
) -> BTreeMap<String, String> {
    let mut restored = current.clone();
    for entity in entities {
        match snapshot.get(*entity) {
            Some(value) => {
                restored.insert(entity.to_string(), value.clone());
            }
            None => {
                restored.remove(*entity);
            }
        }
    }
    restored
}

// ----------------- RM-1788 branches, RM-1789 snapshots, RM-1790 history

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BranchBook {
    branches: BTreeMap<String, u64>, // branch -> head revision
}

impl BranchBook {
    pub fn create(&mut self, branch: &str, from_revision: u64) -> Ws16Result<()> {
        if self.branches.contains_key(branch) {
            return Err(invalid(format!("branch {branch} exists")));
        }
        self.branches.insert(branch.to_string(), from_revision);
        Ok(())
    }

    pub fn advance(&mut self, branch: &str) -> Ws16Result<u64> {
        let head = self
            .branches
            .get_mut(branch)
            .ok_or_else(|| invalid(format!("unknown branch {branch}")))?;
        *head += 1;
        Ok(*head)
    }

    pub fn head(&self, branch: &str) -> Option<u64> {
        self.branches.get(branch).copied()
    }
}

/// Immutable snapshot with a SHA-256 digest (the earlier
/// collab model used FNV; this is cryptographic).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub label: String,
    pub revision: u64,
    pub sha256: String,
}

impl Snapshot {
    pub fn take(label: &str, revision: u64, payload: &[u8]) -> Self {
        Self {
            label: label.to_string(),
            revision,
            sha256: sha256_hex(payload),
        }
    }

    pub fn verify(&self, payload: &[u8]) -> bool {
        self.sha256 == sha256_hex(payload)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEvent {
    pub at_s: u64,
    pub kind: &'static str, // edit | script | render | approval
    pub summary: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HistoryBook {
    events: Vec<HistoryEvent>,
}

impl HistoryBook {
    pub fn record(&mut self, event: HistoryEvent) {
        self.events.push(event);
        self.events.sort_by_key(|e| e.at_s);
    }

    pub fn between(&self, from_s: u64, to_s: u64) -> Vec<&HistoryEvent> {
        self.events
            .iter()
            .filter(|e| e.at_s >= from_s && e.at_s <= to_s)
            .collect()
    }
}

// ------------------------------------------ RM-1793 share links

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareScope {
    View,
    Comment,
    Download,
}

/// Share link with expiry, scope, revocation and watermark
/// option. Only the SHA-256 token hash is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareLink {
    pub token_hash: String,
    pub scope: ShareScope,
    pub expires_s: u64,
    pub watermark: bool,
    pub revoked: bool,
}

impl ShareLink {
    pub fn create(token: &str, scope: ShareScope, expires_s: u64, watermark: bool) -> Self {
        Self {
            token_hash: sha256_hex(token.as_bytes()),
            scope,
            expires_s,
            watermark,
            revoked: false,
        }
    }

    pub fn allows(&self, token: &str, now_s: u64, scope: ShareScope) -> bool {
        !self.revoked
            && now_s < self.expires_s
            && self.token_hash == sha256_hex(token.as_bytes())
            && (self.scope == scope || self.scope == ShareScope::Download)
    }

    pub fn revoke(&mut self) {
        self.revoked = true;
    }
}

// ------------------------------------------ RM-1794 notifications

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub recipient: String,
    pub kind: &'static str, // mention | approval | failure | completed
    pub dedupe_key: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationBook {
    sent: Vec<Notification>,
}

impl NotificationBook {
    /// Fan out to recipients, deduplicated by key+recipient.
    /// Returns how many new notifications were queued.
    pub fn fanout(&mut self, recipients: &[&str], kind: &'static str, dedupe_key: &str) -> usize {
        let mut added = 0;
        for recipient in recipients {
            let exists = self
                .sent
                .iter()
                .any(|n| n.recipient == *recipient && n.dedupe_key == dedupe_key);
            if !exists {
                self.sent.push(Notification {
                    recipient: recipient.to_string(),
                    kind,
                    dedupe_key: dedupe_key.to_string(),
                });
                added += 1;
            }
        }
        added
    }

    pub fn inbox(&self, recipient: &str) -> Vec<&Notification> {
        self.sent
            .iter()
            .filter(|n| n.recipient == recipient)
            .collect()
    }
}

// ------------------------------------------ RM-1796 chaos harness

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChaosFault {
    WorkerLoss,
    DuplicateCommit,
    PartialUpload,
    Partition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChaosReport {
    pub fault: ChaosFault,
    pub invariants_held: bool,
    pub notes: Vec<String>,
}

/// In-memory chaos scenarios over the models above: worker
/// loss requeues via visibility expiry, duplicate commits
/// stay exactly-once, partial uploads fail verification,
/// partitions refuse cross-tenant access. Real-process
/// chaos remains owed.
pub fn run_chaos_scenario(fault: ChaosFault) -> ChaosReport {
    let mut notes = Vec::new();
    let held = match fault {
        ChaosFault::WorkerLoss => {
            let deadline = visibility_deadline(100, 30);
            let requeued = visibility_expired(131, deadline);
            notes.push("expired visibility requeues the job".to_string());
            requeued
        }
        ChaosFault::DuplicateCommit => {
            let mut store = CommitStore::default();
            let first = store.commit("job", "chunk-1", "digest");
            let second = store.commit("job", "chunk-1", "digest");
            notes.push("duplicate commit returns original receipt".to_string());
            matches!(first, Ok(r) if !r.duplicate)
                && matches!(second, Ok(r) if r.duplicate)
                && store.len() == 1
        }
        ChaosFault::PartialUpload => {
            let mut backend = MemoryBackend::default();
            let digest = backend.put(b"complete-artifact");
            let partial_ok = backend.get_verified(&digest).is_ok();
            let truncated = sha256_hex(b"complete-art");
            let refused = backend.get_verified(&truncated).is_err();
            notes.push("partial upload digest never verifies".to_string());
            partial_ok && refused
        }
        ChaosFault::Partition => {
            let denied = !tenant_access_allowed("tenant-a", "tenant-b", TenantResource::Artifact);
            notes.push("partitioned tenant cannot cross isolation".to_string());
            denied
        }
    };
    ChaosReport {
        fault,
        invariants_held: held,
        notes,
    }
}

// ------------------------------------------ RM-1797 operator docs

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunbookSection {
    pub title: &'static str,
    pub steps: Vec<&'static str>,
}

pub fn operator_runbook() -> Vec<RunbookSection> {
    vec![
        RunbookSection {
            title: "Scaling",
            steps: vec![
                "read queue depth and SLO report",
                "apply autoscale plan within min/max clamp",
                "drain workers before removal",
            ],
        },
        RunbookSection {
            title: "Recovery",
            steps: vec![
                "restore snapshot, replay journal",
                "run reconciliation repair plan",
                "resume from verified checkpoints only",
            ],
        },
        RunbookSection {
            title: "Security",
            steps: vec![
                "rotate scoped secrets",
                "run leak scan over manifests and logs",
                "review sandbox allowlists",
            ],
        },
    ]
}

// ------------------------------------------ RM-1798 dashboard

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardSnapshot {
    pub queued: u64,
    pub running: u64,
    pub workers_healthy: u32,
    pub workers_total: u32,
    pub spent_milli: u64,
    pub integrity_failures: u64,
    pub alerts: Vec<String>,
}

pub fn dashboard_snapshot(
    queued: u64,
    running: u64,
    workers_healthy: u32,
    workers_total: u32,
    spent_milli: u64,
    integrity_failures: u64,
) -> DashboardSnapshot {
    let mut alerts = Vec::new();
    if workers_healthy < workers_total {
        alerts.push(format!(
            "{} workers unhealthy",
            workers_total - workers_healthy
        ));
    }
    if integrity_failures > 0 {
        alerts.push(format!("{integrity_failures} integrity failures"));
    }
    if queued > running.saturating_mul(10).max(100) {
        alerts.push("queue depth critical".to_string());
    }
    DashboardSnapshot {
        queued,
        running,
        workers_healthy,
        workers_total,
        spent_milli,
        integrity_failures,
        alerts,
    }
}

// ------------------------------------------ RM-1799 acceptance

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptanceStep16 {
    pub actor: &'static str,
    pub action: &'static str,
}

/// Multi-user, multi-agent acceptance production script.
/// Execution end-to-end remains owed.
pub fn acceptance_production_script() -> Vec<AcceptanceStep16> {
    vec![
        AcceptanceStep16 {
            actor: "human-director",
            action: "create project and branch client variant",
        },
        AcceptanceStep16 {
            actor: "agent-animator",
            action: "submit render jobs with dedupe fingerprints",
        },
        AcceptanceStep16 {
            actor: "worker-fleet",
            action: "claim chunks under lease, commit idempotently",
        },
        AcceptanceStep16 {
            actor: "human-director",
            action: "annotate frames and approve shots",
        },
        AcceptanceStep16 {
            actor: "agent-finisher",
            action: "encode, verify manifest, archive backup",
        },
        AcceptanceStep16 {
            actor: "human-director",
            action: "sign off production acceptance",
        },
    ]
}

pub fn validate_acceptance_script(steps: &[AcceptanceStep16]) -> Ws16Result<()> {
    let actors: Vec<&str> = steps.iter().map(|s| s.actor).collect();
    if !actors.contains(&"human-director") || !actors.iter().any(|a| a.starts_with("agent-")) {
        return Err(invalid("acceptance needs both human and agent actors"));
    }
    if steps.len() < 4 {
        return Err(invalid("acceptance script too short"));
    }
    Ok(())
}

// ------------------------------------------ RM-1800 semantics

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliverySemantics {
    ExactlyOnce,
    AtLeastOnce,
    BestEffort,
}

/// Delivery semantics per pipeline operation, stated
/// exactly: commits are exactly-once by key, job delivery
/// is at-least-once (hence idempotent commits), presence
/// and progress are best-effort.
pub fn semantics_table() -> Vec<(&'static str, DeliverySemantics)> {
    vec![
        ("artifact commit", DeliverySemantics::ExactlyOnce),
        ("job delivery", DeliverySemantics::AtLeastOnce),
        ("webhook delivery", DeliverySemantics::AtLeastOnce),
        ("progress events", DeliverySemantics::BestEffort),
        ("presence", DeliverySemantics::BestEffort),
        ("notifications", DeliverySemantics::AtLeastOnce),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_remaining_ws16_items() {
        assert_eq!(WS16_ITEMS.len(), 46);
        let mut ids: Vec<u32> = WS16_ITEMS.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 46);
        for id in 1751..=1800u32 {
            let counted = WS16_COUNTED_PRIOR.contains(&id);
            let written = ids.contains(&id);
            assert!(
                counted ^ written,
                "RM-{id} counted={counted} written={written}"
            );
        }
        let partial = WS16_ITEMS
            .iter()
            .filter(|i| i.status == ItemStatus::Partial)
            .count();
        let model = WS16_ITEMS
            .iter()
            .filter(|i| i.status == ItemStatus::Model)
            .count();
        assert_eq!((partial, model), (24, 22));
        assert!(WS16_ITEMS
            .iter()
            .all(|i| !i.evidence.is_empty() && !i.gap.is_empty()));
    }

    #[test]
    fn job_queue_worker_law() {
        let job = JobRecord {
            id: "job-1".to_string(),
            kind: JobKind16::Render,
            tenant: "studio".to_string(),
            units: 120,
            input_digest: sha256_hex(b"scene"),
            created_s: 10,
        };
        job.validate().unwrap();
        let mut bad = job.clone();
        bad.units = 0;
        assert!(bad.validate().is_err());

        assert!(visibility_expired(131, visibility_deadline(100, 30)));
        assert!(!visibility_expired(129, visibility_deadline(100, 30)));
        let policy = DeadLetterPolicy {
            max_attempts: 3,
            poison_after_same_error: 2,
        };
        assert!(policy.should_dead_letter(3, 0));
        assert!(policy.should_dead_letter(1, 2));
        assert!(!policy.should_dead_letter(1, 1));

        let mut running = BTreeMap::new();
        running.insert("a".to_string(), 5u64);
        running.insert("b".to_string(), 1u64);
        assert_eq!(fair_pick(&["a", "b"], &running), Some("b"));

        let worker = WorkerRecord {
            id: "w1".to_string(),
            version: (2, 0),
            capabilities: vec!["render".to_string()],
            capacity: 2,
            running: 1,
            last_heartbeat_s: 100,
            draining: false,
        };
        worker.admit(110, (1, 0), "render").unwrap();
        assert!(worker.admit(200, (1, 0), "render").is_err());
        assert!(worker.admit(110, (3, 0), "render").is_err());
        assert!(worker.admit(110, (1, 0), "encode").is_err());
    }

    #[test]
    fn retries_commits_backends_cache() {
        assert_eq!(classify_failure("worker.timeout"), FailureClass::Transient);
        assert_eq!(classify_failure("input.invalid"), FailureClass::Permanent);
        assert_eq!(classify_failure("artifact.corrupt"), FailureClass::Poison);
        assert_eq!(classify_failure("budget.exceeded"), FailureClass::Budget);
        let schedule = backoff_schedule("job-1", FailureClass::Transient, 4);
        assert_eq!(schedule.len(), 4);
        assert!(schedule.windows(2).all(|w| w[0] <= w[1] * 2));
        assert!(backoff_schedule("job-1", FailureClass::Permanent, 4).is_empty());

        let mut store = CommitStore::default();
        assert!(!store.commit("j", "t", "d1").unwrap().duplicate);
        assert!(store.commit("j", "t", "d1").unwrap().duplicate);
        assert!(store.commit("j", "t", "d2").is_err());

        assert!(backend_address(BackendKind::ObjectStorage, "t", "d").starts_with("s3://"));
        assert!(backend_execution(BackendKind::Local).is_ok());
        assert_eq!(
            backend_execution(BackendKind::Network).unwrap_err().code(),
            "ws16.unsupported_execution"
        );
        let mut backend = MemoryBackend::default();
        let digest = backend.put(b"frames");
        assert_eq!(backend.get_verified(&digest).unwrap(), b"frames");
        assert!(backend.get_verified("missing").is_err());

        let key = cache_key(CacheKind::Frame, "in", "params");
        assert_eq!(key, cache_key(CacheKind::Frame, "in", "params"));
        assert_ne!(key, cache_key(CacheKind::Rig, "in", "params"));
        let mut cache = ContentCache::new(1);
        cache.put(&key, 10);
        assert_eq!(cache.get(&key), Some(10));
        assert_eq!(cache.put("other", 10), vec![key]);
    }

    #[test]
    fn dag_matching_pools_quotas_progress_logs() {
        let mut deps = BTreeMap::new();
        deps.insert("import".to_string(), Vec::new());
        deps.insert("sim".to_string(), vec!["import".to_string()]);
        deps.insert("render".to_string(), vec!["sim".to_string()]);
        deps.insert("audio".to_string(), vec!["import".to_string()]);
        deps.insert(
            "encode".to_string(),
            vec!["render".to_string(), "audio".to_string()],
        );
        let waves = execution_waves(&deps).unwrap();
        assert_eq!(waves.len(), 4);
        assert_eq!(waves[0], vec!["import".to_string()]);
        let mut cyclic = BTreeMap::new();
        cyclic.insert("a".to_string(), vec!["b".to_string()]);
        cyclic.insert("b".to_string(), vec!["a".to_string()]);
        assert!(execution_waves(&cyclic).is_err());

        let need = ResourceNeed {
            cpu_cores: 4,
            memory_mb: 4096,
            gpu: true,
            codec: Some("h264".to_string()),
            allow_software_fallback: true,
        };
        let gpu_worker = WorkerResources {
            id: "gpu".to_string(),
            cpu_cores: 8,
            memory_mb: 8192,
            gpu: true,
            codecs: vec!["h264".to_string()],
        };
        assert_eq!(match_worker(&need, &gpu_worker).unwrap(), 100);
        let cpu_worker = WorkerResources {
            gpu: false,
            ..gpu_worker.clone()
        };
        assert_eq!(match_worker(&need, &cpu_worker).unwrap(), 40);
        let strict = ResourceNeed {
            allow_software_fallback: false,
            ..need.clone()
        };
        assert!(match_worker(&strict, &cpu_worker).is_err());

        let pool = GpuPool {
            name: "vega".to_string(),
            device: "Vega 7".to_string(),
            driver: "RADV".to_string(),
            workers: 1,
            benchmark_ms_per_frame: Some(33),
        };
        pool.validate().unwrap();
        assert_eq!(benchmark_judge(&pool, true).unwrap(), 33);
        assert!(benchmark_judge(&pool, false).is_err());

        assert!(PriorityClass::Interactive > PriorityClass::Review);
        assert!(PriorityClass::Review.weight() > PriorityClass::Batch.weight());
        let mut quotas = QuotaBook::new(1, 2, 2);
        quotas.admit("p", "u", "pool").unwrap();
        assert!(quotas.admit("p", "u2", "pool").is_err());
        quotas.release("p", "u", "pool");
        quotas.admit("p", "u2", "pool").unwrap();

        let mut progress = ProgressStream::default();
        progress.push("running", 10, 100).unwrap();
        assert_eq!(progress.events[0].remaining_units(), 90);
        assert!(progress.push("running", 5, 100).is_err());
        let mut logs = LogBook::new(2);
        for chunk in ["c1", "c2", "c3"] {
            logs.push(LogLine {
                job: "j".to_string(),
                chunk: Some(chunk.to_string()),
                level: "info",
                message: "done".to_string(),
            });
        }
        assert_eq!(logs.query("j", None).len(), 2);
        assert_eq!(logs.query("j", Some("c3")).len(), 1);
    }

    #[test]
    fn cost_budget_tenant_secrets_sandbox() {
        let rates = RateCard {
            cpu_milli_per_s: 10,
            gpu_milli_per_s: 50,
            storage_milli_per_gb: 5,
            egress_milli_per_gb: 20,
        };
        assert_eq!(cost_estimate_ws16(&rates, 10, 2, 4, 1), 240);
        let mut ledger = BudgetLedger::new(1000);
        assert!(!ledger.reserve(500).unwrap());
        assert!(ledger.reserve(400).unwrap()); // 90% warn
        assert!(ledger.reserve(200).is_err()); // hard stop
        ledger.settle(500, 450);
        ledger.release(400);
        assert_eq!(ledger.spent_milli, 450);

        for resource in [
            TenantResource::Project,
            TenantResource::Artifact,
            TenantResource::Cache,
            TenantResource::Log,
        ] {
            assert!(tenant_access_allowed("a", "a", resource));
            assert!(!tenant_access_allowed("a", "b", resource));
        }

        let plan = secret_injection_plan("studio", &["secret://studio/api-key"]).unwrap();
        assert_eq!(plan[0].env_name, "RM_SECRET_API_KEY");
        assert!(secret_injection_plan("studio", &["secret://other/key"]).is_err());
        assert_eq!(
            leak_scan("token=fixture-secret-value", &["fixture-secret-value"]).len(),
            1
        );
        assert!(leak_scan("token=[redacted]", &["fixture-secret-value"]).is_empty());

        sandbox_check(&["render"], &["/work"], "render", &["/work/a.png"]).unwrap();
        assert!(sandbox_check(&["render"], &["/work"], "shell", &[]).is_err());
        assert!(sandbox_check(&["render"], &["/work"], "render", &["/work/../etc"]).is_err());
    }

    #[test]
    fn reconcile_dedupe_checkpoint_autoscale_slo_audit() {
        let scan = vec![
            ("d1".to_string(), ArtifactState::Verified),
            ("d2".to_string(), ArtifactState::Missing),
            ("d3".to_string(), ArtifactState::Orphaned),
            ("d4".to_string(), ArtifactState::Duplicate),
        ];
        let plan = reconciliation_repair_plan(&scan);
        assert_eq!(plan.len(), 3);
        assert_eq!(plan[1].action, "quarantine");

        let fingerprint = work_fingerprint("render", "in", "params");
        let mut dedupe = DedupeBook::default();
        assert_eq!(dedupe.register(&fingerprint, "job-a"), None);
        assert_eq!(
            dedupe.register(&fingerprint, "job-b"),
            Some("job-a".to_string())
        );

        let units = vec![
            CheckpointUnit {
                unit: "u1".into(),
                digest: "d1".into(),
                verified: true,
            },
            CheckpointUnit {
                unit: "u2".into(),
                digest: "d2".into(),
                verified: false,
            },
            CheckpointUnit {
                unit: "u3".into(),
                digest: "wrong".into(),
                verified: true,
            },
        ];
        let mut expected = BTreeMap::new();
        expected.insert("u1".to_string(), "d1".to_string());
        expected.insert("u2".to_string(), "d2".to_string());
        expected.insert("u3".to_string(), "d3".to_string());
        let (reuse, redo) = checkpoint_resume_plan(&units, &expected);
        assert_eq!(reuse, vec!["u1".to_string()]);
        assert_eq!(redo.len(), 2);

        let scale = autoscale_plan(100, 2, 1, 8, 600, 300);
        assert_eq!(scale.target_workers, 8);
        assert!(scale.actuator_blocked);
        let cooldown = autoscale_plan(100, 2, 1, 8, 10, 300);
        assert_eq!(cooldown.target_workers, 2);

        assert!(slo_judge(1000, 60, 1, 100, 0).pass);
        assert!(!slo_judge(1000, 60, 1, 100, 1).pass);
        assert_eq!(
            audit_completeness(&["submission", "approval"]),
            vec!["cancellation", "access", "deletion"]
        );
    }

    #[test]
    fn webhooks_http_mcp_review_presence_locks() {
        assert_eq!(webhook_delivery_schedule(3), vec![30, 60, 120]);
        assert!(replay_window_ok(1000, 990, 300, "n1", &[]));
        assert!(!replay_window_ok(1000, 990, 300, "n1", &["n1"]));
        assert!(!replay_window_ok(2000, 990, 300, "n2", &[]));

        assert_eq!(
            route_http("POST", "/v1/jobs").unwrap().handler,
            "jobs.submit"
        );
        assert_eq!(
            route_http("POST", "/v1/jobs/j1/cancel").unwrap().job_id,
            Some("j1".to_string())
        );
        assert!(route_http("DELETE", "/v1/jobs/j1").is_err());
        assert!(http_error_body("x", "y").contains("\"code\":\"x\""));
        assert_eq!(mcp_job_tools().len(), 4);

        let comment = AnchoredComment {
            anchor: AnchorKind::Frame,
            anchor_id: "shot-3".to_string(),
            author: "director".to_string(),
            body: "fix timing @animator".to_string(),
            mentions: vec!["@animator".to_string()],
        };
        comment.validate().unwrap();
        let annotation = FrameAnnotation {
            frame: 90,
            fps_num: 30,
            fps_den: 1,
            camera: "cam-a".to_string(),
            note: "key pose".to_string(),
        };
        annotation.validate().unwrap();
        assert_eq!(annotation.timecode(), "00:00:03:00");

        let mut approvals = ApprovalBook::new(ApprovalTarget::Shot, 5, 2);
        assert!(!approvals.approve("a", 5).unwrap());
        assert!(approvals.approve("b", 5).unwrap());
        approvals.advance_revision();
        assert!(!approvals.is_approved());
        assert!(approvals.approve("a", 5).is_err());

        let mut presence = PresenceBook::default();
        presence.heartbeat(Presence {
            actor: "agent".to_string(),
            selection: Some("fox".to_string()),
            task: Some("animate".to_string()),
            last_seen_s: 100,
        });
        assert_eq!(presence.active(110, 30).len(), 1);
        assert_eq!(presence.active(200, 30).len(), 0);

        let mut locks = LockBook::default();
        locks
            .acquire("fox", "agent-a", "animate walk", 0, 60)
            .unwrap();
        assert!(locks.acquire("fox", "agent-b", "edit rig", 10, 60).is_err());
        locks.acquire("fox", "agent-b", "edit rig", 61, 60).unwrap();
        assert!(!locks.release("fox", "agent-a"));
        assert!(locks.release("fox", "agent-b"));
    }

    #[test]
    fn diff_merge_branches_snapshots_history_restore() {
        let base: BTreeMap<String, String> = [("a", "1"), ("b", "2")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let ours: BTreeMap<String, String> = [("a", "9")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let diff = semantic_diff(&base, &ours);
        assert_eq!(diff.get("a"), Some(&"changed"));
        assert_eq!(diff.get("b"), Some(&"removed"));
        // Delete-vs-edit conflicts.
        let theirs: BTreeMap<String, String> = [("a", "1"), ("b", "8")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let (_, conflicts) = merge_entities(&base, &ours, &theirs);
        assert_eq!(conflicts, vec!["b".to_string()]);

        let restored = selective_restore(&ours, &base, &["b"]);
        assert_eq!(restored.get("b").map(|s| s.as_str()), Some("2"));
        assert_eq!(restored.get("a").map(|s| s.as_str()), Some("9"));

        let mut branches = BranchBook::default();
        branches.create("client-variant", 10).unwrap();
        assert!(branches.create("client-variant", 10).is_err());
        assert_eq!(branches.advance("client-variant").unwrap(), 11);
        assert_eq!(branches.head("client-variant"), Some(11));

        let snapshot = Snapshot::take("approved", 11, b"project-bytes");
        assert!(snapshot.verify(b"project-bytes"));
        assert!(!snapshot.verify(b"tampered"));

        let mut history = HistoryBook::default();
        history.record(HistoryEvent {
            at_s: 20,
            kind: "render",
            summary: "r".into(),
        });
        history.record(HistoryEvent {
            at_s: 10,
            kind: "edit",
            summary: "e".into(),
        });
        assert_eq!(history.between(0, 15).len(), 1);
        assert_eq!(history.between(0, 30).len(), 2);
    }

    #[test]
    fn share_notifications_chaos_runbook_dashboard_semantics() {
        let mut link = ShareLink::create("share-token-fixture", ShareScope::Comment, 1000, true);
        assert!(link.allows("share-token-fixture", 500, ShareScope::Comment));
        assert!(!link.allows("share-token-fixture", 500, ShareScope::Download));
        assert!(!link.allows("wrong", 500, ShareScope::Comment));
        assert!(!link.allows("share-token-fixture", 1000, ShareScope::Comment));
        link.revoke();
        assert!(!link.allows("share-token-fixture", 500, ShareScope::Comment));
        assert_ne!(link.token_hash, "share-token-fixture");

        let mut notifications = NotificationBook::default();
        assert_eq!(
            notifications.fanout(&["a", "b"], "approval", "job-1-done"),
            2
        );
        assert_eq!(
            notifications.fanout(&["a", "b"], "approval", "job-1-done"),
            0
        );
        assert_eq!(notifications.inbox("a").len(), 1);

        for fault in [
            ChaosFault::WorkerLoss,
            ChaosFault::DuplicateCommit,
            ChaosFault::PartialUpload,
            ChaosFault::Partition,
        ] {
            assert!(run_chaos_scenario(fault).invariants_held, "{fault:?}");
        }

        assert_eq!(operator_runbook().len(), 3);
        let dashboard = dashboard_snapshot(10, 5, 3, 4, 500, 0);
        assert_eq!(dashboard.alerts.len(), 1);
        assert!(dashboard_snapshot(10, 5, 4, 4, 500, 0).alerts.is_empty());

        validate_acceptance_script(&acceptance_production_script()).unwrap();
        let semantics = semantics_table();
        assert_eq!(semantics.len(), 6);
        assert!(semantics
            .iter()
            .any(|(op, s)| *op == "artifact commit" && *s == DeliverySemantics::ExactlyOnce));
    }
}
