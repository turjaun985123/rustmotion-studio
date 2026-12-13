//! Dependency scheduling (RM-1759), cost/budget (RM-1767,
//! RM-1768), tenant isolation keys (RM-1769), scoped secrets
//! (RM-1770), sandbox path allowlists (RM-1771), signed
//! webhooks (RM-1778) and the stable HTTP/MCP API contract
//! model (RM-1779, RM-1780). Pure logic; no sockets, no env
//! access, secret *values* never enter these types.
//! Plan 3: G06/G10/G11/G12/G19 (D04/D07/D09/D10/D14/D15/D21/
//! D29/D37/D38/D44/D45).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("dependency cycle: {0}")]
    Cycle(String),
    #[error("budget exceeded: {0}")]
    Budget(String),
    #[error("denied: {0}")]
    Denied(String),
}
pub type SResult<T> = Result<T, ScheduleError>;
fn invalid(m: impl Into<String>) -> ScheduleError {
    ScheduleError::Invalid(m.into())
}
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---------- RM-1759 dependency-aware scheduling ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Import,
    Simulation,
    Render,
    Audio,
    Encode,
    Analysis,
    Publish,
}
impl Stage {
    /// Canonical pipeline order used as a scheduling hint.
    pub fn order(self) -> u8 {
        match self {
            Self::Import => 0,
            Self::Simulation => 1,
            Self::Render => 2,
            Self::Audio => 3,
            Self::Encode => 4,
            Self::Analysis => 5,
            Self::Publish => 6,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Simulation => "simulation",
            Self::Render => "render",
            Self::Audio => "audio",
            Self::Encode => "encode",
            Self::Analysis => "analysis",
            Self::Publish => "publish",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DagNode {
    pub id: String,
    pub stage: Stage,
    pub depends_on: Vec<String>,
    pub estimated_secs: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dag {
    pub nodes: BTreeMap<String, DagNode>,
}
impl Dag {
    pub fn add(&mut self, node: DagNode) -> SResult<()> {
        if node.id.is_empty() || self.nodes.contains_key(&node.id) {
            return Err(invalid(format!("empty or duplicate node id '{}'", node.id)));
        }
        self.nodes.insert(node.id.clone(), node);
        Ok(())
    }
    fn validate_refs(&self) -> SResult<()> {
        for node in self.nodes.values() {
            for dep in &node.depends_on {
                if dep == &node.id {
                    return Err(ScheduleError::Cycle(format!(
                        "{} depends on itself",
                        node.id
                    )));
                }
                if !self.nodes.contains_key(dep) {
                    return Err(invalid(format!("{} depends on unknown {dep}", node.id)));
                }
            }
        }
        Ok(())
    }
    /// Deterministic topological order (stage order, then id).
    pub fn topo_order(&self) -> SResult<Vec<String>> {
        self.validate_refs()?;
        let mut done: BTreeSet<String> = BTreeSet::new();
        let mut order = Vec::new();
        while order.len() < self.nodes.len() {
            let mut ready: Vec<&DagNode> = self
                .nodes
                .values()
                .filter(|n| !done.contains(&n.id))
                .filter(|n| n.depends_on.iter().all(|d| done.contains(d)))
                .collect();
            if ready.is_empty() {
                let stuck: Vec<&String> =
                    self.nodes.keys().filter(|id| !done.contains(*id)).collect();
                return Err(ScheduleError::Cycle(format!(
                    "cycle among {}",
                    stuck
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                )));
            }
            ready.sort_by(|a, b| a.stage.order().cmp(&b.stage.order()).then(a.id.cmp(&b.id)));
            let next = ready[0].id.clone();
            done.insert(next.clone());
            order.push(next);
        }
        Ok(order)
    }
    /// Nodes runnable given completed/failed sets. A failed
    /// dependency blocks dependents (they are reported, not run).
    pub fn ready_and_blocked(
        &self,
        completed: &BTreeSet<String>,
        failed: &BTreeSet<String>,
    ) -> (Vec<String>, Vec<String>) {
        let mut ready = Vec::new();
        let mut blocked = Vec::new();
        for node in self.nodes.values() {
            if completed.contains(&node.id) || failed.contains(&node.id) {
                continue;
            }
            if node.depends_on.iter().any(|d| failed.contains(d)) {
                blocked.push(node.id.clone());
            } else if node.depends_on.iter().all(|d| completed.contains(d)) {
                ready.push(node.id.clone());
            }
        }
        ready.sort();
        blocked.sort();
        (ready, blocked)
    }
    /// Longest estimated path (critical path seconds) + path.
    pub fn critical_path(&self) -> SResult<(u64, Vec<String>)> {
        let order = self.topo_order()?;
        let mut best: BTreeMap<String, (u64, Vec<String>)> = BTreeMap::new();
        for id in &order {
            let node = &self.nodes[id];
            let mut candidate = (node.estimated_secs, vec![id.clone()]);
            for dep in &node.depends_on {
                let (secs, path) = &best[dep];
                let total = secs + node.estimated_secs;
                if total > candidate.0 {
                    let mut p = path.clone();
                    p.push(id.clone());
                    candidate = (total, p);
                }
            }
            best.insert(id.clone(), candidate);
        }
        Ok(best
            .into_values()
            .max_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)))
            .unwrap_or((0, Vec::new())))
    }
    /// Parallelism width per topological level.
    pub fn levels(&self) -> SResult<Vec<Vec<String>>> {
        self.validate_refs()?;
        let mut done: BTreeSet<String> = BTreeSet::new();
        let mut levels = Vec::new();
        while done.len() < self.nodes.len() {
            let mut level: Vec<String> = self
                .nodes
                .values()
                .filter(|n| !done.contains(&n.id))
                .filter(|n| n.depends_on.iter().all(|d| done.contains(d)))
                .map(|n| n.id.clone())
                .collect();
            if level.is_empty() {
                return Err(ScheduleError::Cycle("cycle in dag".into()));
            }
            level.sort();
            for id in &level {
                done.insert(id.clone());
            }
            levels.push(level);
        }
        Ok(levels)
    }
}

// ---------- RM-1767 cost estimates, RM-1768 budgets ----------

/// Money in micro-units (1_000_000 = 1 currency unit) to keep
/// arithmetic exact and deterministic.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct CostRates {
    pub cpu_second_micro: u64,
    pub gpu_second_micro: u64,
    pub storage_gb_month_micro: u64,
    pub egress_gb_micro: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct CostEstimate {
    pub cpu_micro: u64,
    pub gpu_micro: u64,
    pub storage_micro: u64,
    pub egress_micro: u64,
}
impl CostEstimate {
    pub fn total_micro(&self) -> u64 {
        self.cpu_micro + self.gpu_micro + self.storage_micro + self.egress_micro
    }
    pub fn plus(&self, other: &CostEstimate) -> CostEstimate {
        CostEstimate {
            cpu_micro: self.cpu_micro + other.cpu_micro,
            gpu_micro: self.gpu_micro + other.gpu_micro,
            storage_micro: self.storage_micro + other.storage_micro,
            egress_micro: self.egress_micro + other.egress_micro,
        }
    }
}
pub fn estimate_cost(
    rates: &CostRates,
    cpu_seconds: u64,
    gpu_seconds: u64,
    storage_bytes: u64,
    storage_days: u64,
    egress_bytes: u64,
) -> CostEstimate {
    const GB: u128 = 1_000_000_000;
    let storage = (u128::from(storage_bytes)
        * u128::from(storage_days)
        * u128::from(rates.storage_gb_month_micro))
        / (GB * 30);
    let egress = (u128::from(egress_bytes) * u128::from(rates.egress_gb_micro)) / GB;
    CostEstimate {
        cpu_micro: cpu_seconds.saturating_mul(rates.cpu_second_micro),
        gpu_micro: gpu_seconds.saturating_mul(rates.gpu_second_micro),
        storage_micro: storage as u64,
        egress_micro: egress as u64,
    }
}

/// RM-1768 budget with warn threshold + hard stop. Spending is
/// reserved before work starts so parallel jobs cannot jointly
/// overshoot silently.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub cap_micro: u64,
    pub warn_at_permille: u32,
    pub spent_micro: u64,
    pub reserved_micro: u64,
    pub hard_stopped: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetVerdict {
    Ok,
    Warn,
    HardStop,
}
impl Budget {
    pub fn new(cap_micro: u64, warn_at_permille: u32) -> SResult<Self> {
        if cap_micro == 0 || warn_at_permille > 1000 {
            return Err(invalid("cap > 0 and warn permille <= 1000 required"));
        }
        Ok(Self {
            cap_micro,
            warn_at_permille,
            spent_micro: 0,
            reserved_micro: 0,
            hard_stopped: false,
        })
    }
    pub fn committed_micro(&self) -> u64 {
        self.spent_micro + self.reserved_micro
    }
    pub fn verdict(&self) -> BudgetVerdict {
        let committed = self.committed_micro();
        if self.hard_stopped || committed >= self.cap_micro {
            BudgetVerdict::HardStop
        } else if committed * 1000 >= self.cap_micro * u64::from(self.warn_at_permille) {
            BudgetVerdict::Warn
        } else {
            BudgetVerdict::Ok
        }
    }
    pub fn reserve(&mut self, estimate_micro: u64) -> SResult<BudgetVerdict> {
        if self.committed_micro() + estimate_micro > self.cap_micro {
            self.hard_stopped = true;
            return Err(ScheduleError::Budget(format!(
                "estimate {estimate_micro} would exceed cap {} (committed {})",
                self.cap_micro,
                self.committed_micro()
            )));
        }
        self.reserved_micro += estimate_micro;
        Ok(self.verdict())
    }
    /// Settle a reservation with actual spend (may differ).
    pub fn settle(&mut self, reserved_micro: u64, actual_micro: u64) {
        self.reserved_micro = self.reserved_micro.saturating_sub(reserved_micro);
        self.spent_micro += actual_micro;
        if self.spent_micro >= self.cap_micro {
            self.hard_stopped = true;
        }
    }
    pub fn release(&mut self, reserved_micro: u64) {
        self.reserved_micro = self.reserved_micro.saturating_sub(reserved_micro);
    }
}

// ---------- RM-1769 tenant isolation keys ----------

/// Every tenant-owned key is prefixed; cross-tenant access is
/// denied by construction, and unprefixed keys are invalid.
pub fn tenant_key(tenant: &str, kind: &str, id: &str) -> SResult<String> {
    for part in [tenant, kind, id] {
        if part.is_empty() || part.contains(['/', '\0']) || part == ".." {
            return Err(invalid(format!("invalid key part '{part}'")));
        }
    }
    Ok(format!("tenant/{tenant}/{kind}/{id}"))
}
pub fn key_belongs_to(key: &str, tenant: &str) -> bool {
    key.strip_prefix("tenant/")
        .and_then(|rest| rest.split('/').next())
        .map(|t| t == tenant)
        .unwrap_or(false)
}
pub fn authorize_key(key: &str, tenant: &str) -> SResult<()> {
    if key_belongs_to(key, tenant) {
        Ok(())
    } else {
        Err(ScheduleError::Denied(format!(
            "key {key} is not visible to tenant {tenant}"
        )))
    }
}

// ---------- RM-1770 scoped secrets (references only) ----------

/// A secret *reference*: name + scope + expiry. The value is
/// resolved by the worker runtime at exec time and never
/// serialized into manifests/logs (see `redact`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecretRef {
    pub name: String,
    pub tenant: String,
    pub job_id: String,
    pub expires_at: u64,
    pub inject_as_env: String,
}
impl SecretRef {
    pub fn new(
        name: &str,
        tenant: &str,
        job_id: &str,
        expires_at: u64,
        env: &str,
    ) -> SResult<Self> {
        if name.is_empty()
            || !env
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            || env.is_empty()
        {
            return Err(invalid("secret name required; env must be UPPER_SNAKE"));
        }
        Ok(Self {
            name: name.into(),
            tenant: tenant.into(),
            job_id: job_id.into(),
            expires_at,
            inject_as_env: env.into(),
        })
    }
    pub fn usable_by(&self, tenant: &str, job_id: &str, now: u64) -> bool {
        self.tenant == tenant && self.job_id == job_id && now < self.expires_at
    }
    /// Manifest-safe rendering: reference only, never a value.
    pub fn manifest_entry(&self) -> String {
        format!(
            "secret://{}/{} (env {})",
            self.tenant, self.name, self.inject_as_env
        )
    }
}
/// Redact known secret values and common credential shapes
/// from a log line before it is stored (RM-1766/1770).
pub fn redact(text: &str, secret_values: &[&str]) -> String {
    let mut out = text.to_string();
    for value in secret_values {
        if value.len() >= 4 {
            out = out.replace(value, "[REDACTED]");
        }
    }
    // Bearer / token= / password= shapes.
    for marker in ["Bearer ", "token=", "password=", "api_key=", "secret="] {
        let mut search_from = 0;
        while let Some(rel) = out[search_from..].find(marker) {
            let start = search_from + rel + marker.len();
            let end = out[start..]
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                .map(|i| start + i)
                .unwrap_or(out.len());
            if end > start && &out[start..end] != "[REDACTED]" {
                out.replace_range(start..end, "[REDACTED]");
            }
            search_from = start + "[REDACTED]".len();
            if search_from >= out.len() {
                break;
            }
        }
    }
    out
}
pub fn contains_secret(text: &str, secret_values: &[&str]) -> bool {
    secret_values
        .iter()
        .any(|v| v.len() >= 4 && text.contains(v))
}

// ---------- RM-1771 sandbox path allowlist ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SandboxPolicy {
    pub read_roots: Vec<String>,
    pub write_roots: Vec<String>,
    pub allow_network: bool,
    pub max_wall_secs: u64,
    pub max_memory_mb: u64,
}
impl SandboxPolicy {
    pub fn validate(&self) -> SResult<()> {
        if self.write_roots.is_empty() {
            return Err(invalid("sandbox needs at least one write root"));
        }
        if self.max_wall_secs == 0 || self.max_memory_mb == 0 {
            return Err(invalid("wall/memory limits must be > 0"));
        }
        for root in self.read_roots.iter().chain(&self.write_roots) {
            if !root.starts_with('/') || root.split('/').any(|s| s == "..") {
                return Err(invalid(format!(
                    "sandbox root must be absolute, no ..: {root}"
                )));
            }
        }
        Ok(())
    }
    fn under(path: &str, roots: &[String]) -> bool {
        if path.split('/').any(|s| s == "..") || !path.starts_with('/') {
            return false;
        }
        roots.iter().any(|root| {
            let root = root.trim_end_matches('/');
            path == root || path.starts_with(&format!("{root}/"))
        })
    }
    pub fn can_read(&self, path: &str) -> bool {
        Self::under(path, &self.read_roots) || Self::under(path, &self.write_roots)
    }
    pub fn can_write(&self, path: &str) -> bool {
        Self::under(path, &self.write_roots)
    }
    pub fn authorize(&self, path: &str, write: bool) -> SResult<()> {
        let ok = if write {
            self.can_write(path)
        } else {
            self.can_read(path)
        };
        if ok {
            Ok(())
        } else {
            Err(ScheduleError::Denied(format!(
                "sandbox denies {} {path}",
                if write { "write" } else { "read" }
            )))
        }
    }
}

// ---------- RM-1778 signed webhooks + replay protection ----------

/// HMAC-SHA256 built on sha2 (no new deps). Key is supplied by
/// the caller at signing time, never stored in this module.
pub fn hmac_sha256_hex(key: &[u8], message: &[u8]) -> String {
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let ipad: Vec<u8> = key_block.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = key_block.iter().map(|b| b ^ 0x5c).collect();
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(message);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(inner_hash);
    outer
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebhookDelivery {
    pub event_id: String,
    pub event_kind: String,
    pub timestamp: u64,
    pub payload_digest: String,
    pub signature: String,
}
pub fn sign_webhook(
    key: &[u8],
    event_id: &str,
    event_kind: &str,
    timestamp: u64,
    payload: &[u8],
) -> WebhookDelivery {
    let payload_digest = sha256_hex(payload);
    let signed = format!("{timestamp}.{event_id}.{event_kind}.{payload_digest}");
    WebhookDelivery {
        event_id: event_id.into(),
        event_kind: event_kind.into(),
        timestamp,
        payload_digest,
        signature: hmac_sha256_hex(key, signed.as_bytes()),
    }
}
/// Constant-time-ish comparison (lengths are fixed hex).
fn ct_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReplayGuard {
    pub seen_event_ids: BTreeSet<String>,
    pub max_skew_secs: u64,
}
impl ReplayGuard {
    pub fn new(max_skew_secs: u64) -> Self {
        Self {
            seen_event_ids: BTreeSet::new(),
            max_skew_secs,
        }
    }
    pub fn verify(
        &mut self,
        key: &[u8],
        delivery: &WebhookDelivery,
        payload: &[u8],
        now: u64,
    ) -> SResult<()> {
        if now.abs_diff(delivery.timestamp) > self.max_skew_secs {
            return Err(ScheduleError::Denied(
                "webhook timestamp outside skew window".into(),
            ));
        }
        if self.seen_event_ids.contains(&delivery.event_id) {
            return Err(ScheduleError::Denied(format!(
                "replayed webhook event {}",
                delivery.event_id
            )));
        }
        let expected = sign_webhook(
            key,
            &delivery.event_id,
            &delivery.event_kind,
            delivery.timestamp,
            payload,
        );
        if !ct_eq(&expected.signature, &delivery.signature)
            || expected.payload_digest != delivery.payload_digest
        {
            return Err(ScheduleError::Denied("webhook signature mismatch".into()));
        }
        self.seen_event_ids.insert(delivery.event_id.clone());
        Ok(())
    }
}

// ---------- RM-1779/RM-1780 API contract model ----------

pub const PIPELINE_API_VERSION: &str = "v1";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiOperation {
    SubmitJob,
    GetJob,
    ListJobs,
    CancelJob,
    RetryJob,
    ListArtifacts,
    GetArtifact,
    JobLogs,
    JobProgress,
}
impl ApiOperation {
    pub fn http_route(self) -> (&'static str, &'static str) {
        match self {
            Self::SubmitJob => ("POST", "/v1/jobs"),
            Self::GetJob => ("GET", "/v1/jobs/{job_id}"),
            Self::ListJobs => ("GET", "/v1/jobs"),
            Self::CancelJob => ("POST", "/v1/jobs/{job_id}/cancel"),
            Self::RetryJob => ("POST", "/v1/jobs/{job_id}/retry"),
            Self::ListArtifacts => ("GET", "/v1/jobs/{job_id}/artifacts"),
            Self::GetArtifact => ("GET", "/v1/artifacts/{digest}"),
            Self::JobLogs => ("GET", "/v1/jobs/{job_id}/logs"),
            Self::JobProgress => ("GET", "/v1/jobs/{job_id}/progress"),
        }
    }
    pub fn mcp_tool(self) -> &'static str {
        match self {
            Self::SubmitJob => "pipeline_job_submit",
            Self::GetJob => "pipeline_job_get",
            Self::ListJobs => "pipeline_job_list",
            Self::CancelJob => "pipeline_job_cancel",
            Self::RetryJob => "pipeline_job_retry",
            Self::ListArtifacts => "pipeline_artifact_list",
            Self::GetArtifact => "pipeline_artifact_get",
            Self::JobLogs => "pipeline_job_logs",
            Self::JobProgress => "pipeline_job_progress",
        }
    }
    pub fn is_mutating(self) -> bool {
        matches!(self, Self::SubmitJob | Self::CancelJob | Self::RetryJob)
    }
    pub fn requires_approval(self) -> bool {
        // Destructive/expensive/external gate (D38): cancelling
        // a running production job needs explicit approval.
        matches!(self, Self::CancelJob)
    }
    pub fn all() -> [ApiOperation; 9] {
        [
            Self::SubmitJob,
            Self::GetJob,
            Self::ListJobs,
            Self::CancelJob,
            Self::RetryJob,
            Self::ListArtifacts,
            Self::GetArtifact,
            Self::JobLogs,
            Self::JobProgress,
        ]
    }
}
/// Stable error envelope shared by HTTP + MCP surfaces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub hint: String,
}
impl ApiError {
    pub fn from_schedule(err: &ScheduleError) -> Self {
        let (code, retryable, hint) = match err {
            ScheduleError::Invalid(_) => ("invalid_argument", false, "fix the request fields"),
            ScheduleError::Cycle(_) => ("dependency_cycle", false, "break the dependency cycle"),
            ScheduleError::Budget(_) => {
                ("budget_exceeded", false, "raise the cap or shrink the job")
            }
            ScheduleError::Denied(_) => ("denied", false, "check tenant/scope permissions"),
        };
        Self {
            code: code.into(),
            message: err.to_string(),
            retryable,
            hint: hint.into(),
        }
    }
    pub fn http_status(&self) -> u16 {
        match self.code.as_str() {
            "invalid_argument" | "dependency_cycle" => 400,
            "denied" => 403,
            "budget_exceeded" => 402,
            "not_found" => 404,
            "conflict" => 409,
            _ => 500,
        }
    }
}
/// Pagination contract: opaque cursor = last id, bounded page.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageRequest {
    pub limit: usize,
}
impl PageRequest {
    pub fn clamped(limit: usize) -> Self {
        Self {
            limit: limit.clamp(1, 200),
        }
    }
}
pub fn page_ids(
    ids: &[String],
    after: Option<&str>,
    limit: usize,
) -> (Vec<String>, Option<String>) {
    let limit = PageRequest::clamped(limit).limit;
    let start = after
        .and_then(|cursor| ids.iter().position(|id| id == cursor).map(|i| i + 1))
        .unwrap_or(0);
    let page: Vec<String> = ids.iter().skip(start).take(limit).cloned().collect();
    let next = if start + page.len() < ids.len() {
        page.last().cloned()
    } else {
        None
    };
    (page, next)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(id: &str, stage: Stage, deps: &[&str], secs: u64) -> DagNode {
        DagNode {
            id: id.into(),
            stage,
            depends_on: deps.iter().map(|s| s.to_string()).collect(),
            estimated_secs: secs,
        }
    }
    fn pipeline() -> Dag {
        let mut dag = Dag::default();
        dag.add(node("import", Stage::Import, &[], 10)).unwrap();
        dag.add(node("sim", Stage::Simulation, &["import"], 100))
            .unwrap();
        dag.add(node("render", Stage::Render, &["sim"], 600))
            .unwrap();
        dag.add(node("audio", Stage::Audio, &["import"], 50))
            .unwrap();
        dag.add(node("encode", Stage::Encode, &["render", "audio"], 120))
            .unwrap();
        dag
    }
    #[test]
    fn dag_order_levels_critical_path() {
        let dag = pipeline();
        let order = dag.topo_order().unwrap();
        assert_eq!(order[0], "import");
        assert_eq!(order.last().unwrap(), "encode");
        assert!(
            order.iter().position(|i| i == "render") < order.iter().position(|i| i == "encode")
        );
        let (secs, path) = dag.critical_path().unwrap();
        assert_eq!(secs, 10 + 100 + 600 + 120);
        assert_eq!(path, vec!["import", "sim", "render", "encode"]);
        assert_eq!(dag.levels().unwrap().len(), 4);
    }
    #[test]
    fn dag_cycle_and_blocked() {
        let mut dag = Dag::default();
        dag.add(node("a", Stage::Render, &["b"], 1)).unwrap();
        dag.add(node("b", Stage::Render, &["a"], 1)).unwrap();
        assert!(matches!(dag.topo_order(), Err(ScheduleError::Cycle(_))));
        let dag = pipeline();
        let completed: BTreeSet<String> = ["import".to_string()].into();
        let failed: BTreeSet<String> = ["sim".to_string()].into();
        let (ready, blocked) = dag.ready_and_blocked(&completed, &failed);
        assert_eq!(ready, vec!["audio".to_string()]);
        assert_eq!(blocked, vec!["render".to_string()]);
    }
    #[test]
    fn cost_estimate_exact() {
        let rates = CostRates {
            cpu_second_micro: 100,
            gpu_second_micro: 1000,
            storage_gb_month_micro: 30_000,
            egress_gb_micro: 50_000,
        };
        let est = estimate_cost(&rates, 60, 60, 1_000_000_000, 30, 2_000_000_000);
        assert_eq!(est.cpu_micro, 6_000);
        assert_eq!(est.gpu_micro, 60_000);
        assert_eq!(est.storage_micro, 30_000);
        assert_eq!(est.egress_micro, 100_000);
        assert_eq!(est.total_micro(), 196_000);
    }
    #[test]
    fn budget_reserve_warn_hard_stop() {
        let mut b = Budget::new(1000, 800).unwrap();
        assert_eq!(b.reserve(500).unwrap(), BudgetVerdict::Ok);
        assert_eq!(b.reserve(300).unwrap(), BudgetVerdict::Warn);
        assert!(b.reserve(201).is_err());
        assert!(b.hard_stopped);
        let mut b2 = Budget::new(1000, 800).unwrap();
        b2.reserve(900).unwrap();
        b2.settle(900, 950);
        assert_eq!(b2.spent_micro, 950);
        assert_eq!(b2.reserved_micro, 0);
    }
    #[test]
    fn tenant_keys_isolate() {
        let key = tenant_key("tenant-a", "artifact", "abc").unwrap();
        assert!(key_belongs_to(&key, "tenant-a"));
        assert!(!key_belongs_to(&key, "tenant-b"));
        assert!(authorize_key(&key, "tenant-b").is_err());
        assert!(tenant_key("../evil", "artifact", "x").is_err());
        assert!(!key_belongs_to("artifact/abc", "tenant-a"));
    }
    #[test]
    fn secrets_scoped_and_redacted() {
        let s = SecretRef::new("render-token", "tenant-a", "job-1", 2000, "RENDER_TOKEN").unwrap();
        assert!(s.usable_by("tenant-a", "job-1", 1000));
        assert!(!s.usable_by("tenant-a", "job-2", 1000));
        assert!(!s.usable_by("tenant-a", "job-1", 2000));
        assert!(!s.manifest_entry().contains("value"));
        let line = "auth Bearer abc123secret token=xyz999 done";
        let clean = redact(line, &["abc123secret"]);
        assert!(!clean.contains("abc123secret") && !clean.contains("xyz999"));
        assert!(contains_secret(line, &["abc123secret"]));
        assert!(!contains_secret(&clean, &["abc123secret"]));
    }
    #[test]
    fn sandbox_allowlists() {
        let policy = SandboxPolicy {
            read_roots: vec!["/srv/assets".into()],
            write_roots: vec!["/srv/work/job-1".into()],
            allow_network: false,
            max_wall_secs: 3600,
            max_memory_mb: 8192,
        };
        policy.validate().unwrap();
        assert!(policy.can_read("/srv/assets/fox.glb"));
        assert!(policy.can_write("/srv/work/job-1/frame.png"));
        assert!(!policy.can_write("/srv/assets/fox.glb"));
        assert!(!policy.can_read("/etc/passwd"));
        assert!(!policy.can_read("/srv/assets/../secret"));
        assert!(!policy.can_read("/srv/assets-evil/x"));
        assert!(policy.authorize("/etc/passwd", false).is_err());
    }
    #[test]
    fn webhook_sign_verify_replay() {
        // RFC 4231 test case 1 for HMAC-SHA-256.
        let key = [0x0bu8; 20];
        assert_eq!(
            hmac_sha256_hex(&key, b"Hi There"),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        let delivery = sign_webhook(b"signing-key", "evt-1", "job.succeeded", 1000, b"{}");
        let mut guard = ReplayGuard::new(300);
        guard
            .verify(b"signing-key", &delivery, b"{}", 1100)
            .unwrap();
        assert!(guard
            .verify(b"signing-key", &delivery, b"{}", 1100)
            .is_err()); // replay
        let d2 = sign_webhook(b"signing-key", "evt-2", "job.succeeded", 1000, b"{}");
        assert!(guard.verify(b"wrong-key", &d2, b"{}", 1100).is_err());
        assert!(guard.verify(b"signing-key", &d2, b"{}", 5000).is_err()); // skew
        assert!(guard
            .verify(b"signing-key", &d2, b"tampered", 1100)
            .is_err());
    }
    #[test]
    fn api_contract_routes_and_errors() {
        for op in ApiOperation::all() {
            let (method, route) = op.http_route();
            assert!(method == "GET" || method == "POST");
            assert!(route.starts_with("/v1/"));
            assert!(op.mcp_tool().starts_with("pipeline_"));
        }
        assert!(ApiOperation::CancelJob.requires_approval());
        assert!(!ApiOperation::GetJob.is_mutating());
        let err = ApiError::from_schedule(&ScheduleError::Budget("over".into()));
        assert_eq!(err.http_status(), 402);
        let ids: Vec<String> = (0..5).map(|i| format!("job-{i}")).collect();
        let (page, next) = page_ids(&ids, None, 2);
        assert_eq!(page, vec!["job-0", "job-1"]);
        assert_eq!(next.as_deref(), Some("job-1"));
        let (page2, next2) = page_ids(&ids, next.as_deref(), 200);
        assert_eq!(page2.len(), 3);
        assert!(next2.is_none());
    }
}
