//! Worker registry, resource matching, GPU pools, quotas and
//! autoscaling signals (RM-1753, RM-1760, RM-1761, RM-1763,
//! RM-1775). Pure logic over injected time; registration
//! transport and actual scaling actuators are integration.
//! Plan 3: G07/G08/G13 (D02/D09/D12/D13/D14/D16/D21/D32/D34).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const WORKER_MODEL_VERSION: u32 = 1;
pub const DEFAULT_HEARTBEAT_STALE_SECS: u64 = 90;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkerError {
    #[error("invalid worker: {0}")]
    Invalid(String),
    #[error("unknown worker: {0}")]
    Unknown(String),
    #[error("quota exceeded: {0}")]
    Quota(String),
    #[error("no eligible worker: {0}")]
    NoEligible(String),
}
pub type WResult<T> = Result<T, WorkerError>;
fn invalid(m: impl Into<String>) -> WorkerError {
    WorkerError::Invalid(m.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WorkerHealth {
    #[default]
    Healthy,
    Degraded,
    Draining,
    Offline,
}
impl WorkerHealth {
    pub fn accepts_work(self) -> bool {
        matches!(self, Self::Healthy | Self::Degraded)
    }
}

/// RM-1761 GPU device metadata. Benchmark score is a measured
/// relative number supplied by the worker's own bench run;
/// 0 = unmeasured (never invented here).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpuDevice {
    pub name: String,
    pub vendor: String,
    pub driver_version: String,
    pub vram_mb: u64,
    pub benchmark_score: u64,
    pub software_fallback: bool,
}
impl GpuDevice {
    pub fn validate(&self) -> WResult<()> {
        if self.name.is_empty() || self.driver_version.is_empty() {
            return Err(invalid("gpu name and driver_version are required"));
        }
        if !self.software_fallback && self.vram_mb == 0 {
            return Err(invalid("hardware gpu must report vram_mb > 0"));
        }
        Ok(())
    }
}

/// RM-1753 worker record: capabilities, versions, health,
/// capacity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Worker {
    pub id: String,
    pub tenant_scope: Option<String>, // None = shared pool
    pub pool: String,
    pub capabilities: Vec<String>,
    pub codecs: Vec<String>,
    pub agent_version: String,
    pub engine_version: String,
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub gpus: Vec<GpuDevice>,
    pub max_concurrent: u32,
    pub running: u32,
    pub health: WorkerHealth,
    pub registered_at: u64,
    pub last_heartbeat: u64,
    pub completed_tasks: u64,
    pub failed_tasks: u64,
}
impl Worker {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        pool: &str,
        capabilities: Vec<String>,
        agent_version: &str,
        engine_version: &str,
        cpu_cores: u32,
        memory_mb: u64,
        max_concurrent: u32,
        now: u64,
    ) -> WResult<Self> {
        if id.is_empty() || pool.is_empty() {
            return Err(invalid("worker id and pool are required"));
        }
        if cpu_cores == 0 || memory_mb == 0 || max_concurrent == 0 {
            return Err(invalid("cpu/memory/max_concurrent must be > 0"));
        }
        if agent_version.is_empty() || engine_version.is_empty() {
            return Err(invalid("agent_version and engine_version are required"));
        }
        Ok(Self {
            id: id.into(),
            tenant_scope: None,
            pool: pool.into(),
            capabilities,
            codecs: Vec::new(),
            agent_version: agent_version.into(),
            engine_version: engine_version.into(),
            cpu_cores,
            memory_mb,
            gpus: Vec::new(),
            max_concurrent,
            running: 0,
            health: WorkerHealth::Healthy,
            registered_at: now,
            last_heartbeat: now,
            completed_tasks: 0,
            failed_tasks: 0,
        })
    }
    pub fn free_slots(&self) -> u32 {
        self.max_concurrent.saturating_sub(self.running)
    }
    pub fn is_stale(&self, now: u64, stale_after: u64) -> bool {
        now.saturating_sub(self.last_heartbeat) > stale_after
    }
    pub fn effective_health(&self, now: u64, stale_after: u64) -> WorkerHealth {
        if self.is_stale(now, stale_after) {
            WorkerHealth::Offline
        } else {
            self.health
        }
    }
    pub fn failure_rate_permille(&self) -> Option<u32> {
        let total = self.completed_tasks + self.failed_tasks;
        (total > 0).then(|| ((self.failed_tasks * 1000) / total) as u32)
    }
    pub fn best_gpu_score(&self) -> u64 {
        self.gpus
            .iter()
            .map(|g| g.benchmark_score)
            .max()
            .unwrap_or(0)
    }
    pub fn has_hardware_gpu(&self) -> bool {
        self.gpus.iter().any(|g| !g.software_fallback)
    }
}

/// RM-1760 resource requirements for one task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ResourceRequest {
    pub min_cpu_cores: u32,
    pub min_memory_mb: u64,
    pub requires_gpu: bool,
    pub min_vram_mb: u64,
    pub required_capabilities: Vec<String>,
    pub required_codecs: Vec<String>,
    /// Software rendering acceptable when no GPU matches
    /// (explicit quality/perf tradeoff, never silent).
    pub allow_software_fallback: bool,
    pub min_engine_version: Option<String>,
}

/// Compare dotted numeric versions; missing parts are 0.
pub fn version_at_least(have: &str, want: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split(['.', '-'])
            .map(|p| {
                p.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
            })
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    let (h, w) = (parse(have), parse(want));
    for i in 0..h.len().max(w.len()) {
        let (a, b) = (
            h.get(i).copied().unwrap_or(0),
            w.get(i).copied().unwrap_or(0),
        );
        if a != b {
            return a > b;
        }
    }
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchVerdict {
    pub worker_id: String,
    pub eligible: bool,
    pub score: i64,
    pub reasons: Vec<String>,
    pub uses_software_fallback: bool,
}

/// Score one worker for one request. Ineligible verdicts carry
/// every failing reason (operator-visible, RM-1776).
pub fn match_worker(
    worker: &Worker,
    req: &ResourceRequest,
    tenant: &str,
    now: u64,
) -> MatchVerdict {
    let mut reasons = Vec::new();
    let mut uses_fallback = false;
    if let Some(scope) = &worker.tenant_scope {
        if scope != tenant {
            reasons.push(format!("worker scoped to tenant {scope}"));
        }
    }
    if !worker
        .effective_health(now, DEFAULT_HEARTBEAT_STALE_SECS)
        .accepts_work()
    {
        reasons.push("worker not accepting work".into());
    }
    if worker.free_slots() == 0 {
        reasons.push("no free concurrency slots".into());
    }
    if worker.cpu_cores < req.min_cpu_cores {
        reasons.push(format!("cpu {} < {}", worker.cpu_cores, req.min_cpu_cores));
    }
    if worker.memory_mb < req.min_memory_mb {
        reasons.push(format!(
            "memory {}MB < {}MB",
            worker.memory_mb, req.min_memory_mb
        ));
    }
    for cap in &req.required_capabilities {
        if !worker.capabilities.contains(cap) {
            reasons.push(format!("missing capability {cap}"));
        }
    }
    for codec in &req.required_codecs {
        if !worker.codecs.contains(codec) {
            reasons.push(format!("missing codec {codec}"));
        }
    }
    if let Some(min) = &req.min_engine_version {
        if !version_at_least(&worker.engine_version, min) {
            reasons.push(format!("engine {} < {min}", worker.engine_version));
        }
    }
    if req.requires_gpu {
        let hw_ok = worker
            .gpus
            .iter()
            .any(|g| !g.software_fallback && g.vram_mb >= req.min_vram_mb);
        if !hw_ok {
            if req.allow_software_fallback && worker.gpus.iter().any(|g| g.software_fallback) {
                uses_fallback = true;
            } else {
                reasons.push("no gpu meeting vram requirement".into());
            }
        }
    }
    let eligible = reasons.is_empty();
    // Prefer: hardware GPU score, free slots, low failure rate,
    // least loaded. Fallback workers rank below hardware.
    let mut score: i64 = 0;
    if eligible {
        score += worker.best_gpu_score().min(10_000) as i64;
        score += i64::from(worker.free_slots()) * 10;
        score -= i64::from(worker.running) * 25;
        score -= i64::from(worker.failure_rate_permille().unwrap_or(0)) / 10;
        if uses_fallback {
            score -= 5_000;
        }
        if worker.health == WorkerHealth::Degraded {
            score -= 500;
        }
    }
    MatchVerdict {
        worker_id: worker.id.clone(),
        eligible,
        score,
        reasons,
        uses_software_fallback: uses_fallback,
    }
}

/// RM-1763 quotas per project / user / pool. 0 = unlimited.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Quota {
    pub max_concurrent_jobs: u32,
    pub max_queued_jobs: u32,
    pub max_units_per_day: u64,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuotaBook {
    pub by_project: BTreeMap<String, Quota>,
    pub by_user: BTreeMap<String, Quota>,
    pub by_pool: BTreeMap<String, Quota>,
    pub running_by_project: BTreeMap<String, u32>,
    pub running_by_user: BTreeMap<String, u32>,
    pub running_by_pool: BTreeMap<String, u32>,
    pub units_today_by_project: BTreeMap<String, u64>,
}
impl QuotaBook {
    fn check(
        map: &BTreeMap<String, Quota>,
        running: &BTreeMap<String, u32>,
        key: &str,
        scope: &str,
    ) -> WResult<()> {
        if let Some(q) = map.get(key) {
            if q.max_concurrent_jobs > 0
                && running.get(key).copied().unwrap_or(0) >= q.max_concurrent_jobs
            {
                return Err(WorkerError::Quota(format!(
                    "{scope} {key} at concurrent limit {}",
                    q.max_concurrent_jobs
                )));
            }
        }
        Ok(())
    }
    pub fn admit(&self, project: &str, user: &str, pool: &str, units: u64) -> WResult<()> {
        Self::check(
            &self.by_project,
            &self.running_by_project,
            project,
            "project",
        )?;
        Self::check(&self.by_user, &self.running_by_user, user, "user")?;
        Self::check(&self.by_pool, &self.running_by_pool, pool, "pool")?;
        if let Some(q) = self.by_project.get(project) {
            if q.max_units_per_day > 0
                && self
                    .units_today_by_project
                    .get(project)
                    .copied()
                    .unwrap_or(0)
                    + units
                    > q.max_units_per_day
            {
                return Err(WorkerError::Quota(format!(
                    "project {project} daily unit quota exceeded"
                )));
            }
        }
        Ok(())
    }
    pub fn acquire(&mut self, project: &str, user: &str, pool: &str, units: u64) -> WResult<()> {
        self.admit(project, user, pool, units)?;
        *self.running_by_project.entry(project.into()).or_default() += 1;
        *self.running_by_user.entry(user.into()).or_default() += 1;
        *self.running_by_pool.entry(pool.into()).or_default() += 1;
        *self
            .units_today_by_project
            .entry(project.into())
            .or_default() += units;
        Ok(())
    }
    pub fn release(&mut self, project: &str, user: &str, pool: &str) {
        for (map, key) in [
            (&mut self.running_by_project, project),
            (&mut self.running_by_user, user),
            (&mut self.running_by_pool, pool),
        ] {
            if let Some(v) = map.get_mut(key) {
                *v = v.saturating_sub(1);
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkerRegistry {
    pub version: u32,
    pub workers: BTreeMap<String, Worker>,
}
impl WorkerRegistry {
    pub fn new() -> Self {
        Self {
            version: WORKER_MODEL_VERSION,
            workers: BTreeMap::new(),
        }
    }
    pub fn register(&mut self, mut worker: Worker) -> WResult<()> {
        for gpu in &worker.gpus {
            gpu.validate()?;
        }
        // Re-registration (agent restart) preserves task counters.
        if let Some(old) = self.workers.get(&worker.id) {
            worker.completed_tasks = old.completed_tasks;
            worker.failed_tasks = old.failed_tasks;
            worker.registered_at = old.registered_at;
        }
        self.workers.insert(worker.id.clone(), worker);
        Ok(())
    }
    pub fn heartbeat(
        &mut self,
        id: &str,
        running: u32,
        health: WorkerHealth,
        now: u64,
    ) -> WResult<()> {
        let w = self
            .workers
            .get_mut(id)
            .ok_or_else(|| WorkerError::Unknown(id.into()))?;
        w.last_heartbeat = now;
        w.running = running.min(w.max_concurrent);
        w.health = health;
        Ok(())
    }
    pub fn drain(&mut self, id: &str) -> WResult<()> {
        let w = self
            .workers
            .get_mut(id)
            .ok_or_else(|| WorkerError::Unknown(id.into()))?;
        w.health = WorkerHealth::Draining;
        Ok(())
    }
    pub fn record_outcome(&mut self, id: &str, succeeded: bool) -> WResult<()> {
        let w = self
            .workers
            .get_mut(id)
            .ok_or_else(|| WorkerError::Unknown(id.into()))?;
        if succeeded {
            w.completed_tasks += 1;
        } else {
            w.failed_tasks += 1;
        }
        w.running = w.running.saturating_sub(1);
        Ok(())
    }
    /// Best eligible worker, deterministic tie-break by id.
    pub fn pick(&self, req: &ResourceRequest, tenant: &str, now: u64) -> WResult<MatchVerdict> {
        let mut verdicts: Vec<MatchVerdict> = self
            .workers
            .values()
            .map(|w| match_worker(w, req, tenant, now))
            .filter(|v| v.eligible)
            .collect();
        verdicts.sort_by(|a, b| b.score.cmp(&a.score).then(a.worker_id.cmp(&b.worker_id)));
        verdicts.into_iter().next().ok_or_else(|| {
            WorkerError::NoEligible(format!("no worker satisfies request for tenant {tenant}"))
        })
    }
    pub fn pool_capacity(&self, pool: &str, now: u64) -> PoolCapacity {
        let mut cap = PoolCapacity {
            pool: pool.into(),
            ..Default::default()
        };
        for w in self.workers.values().filter(|w| w.pool == pool) {
            cap.workers += 1;
            match w.effective_health(now, DEFAULT_HEARTBEAT_STALE_SECS) {
                WorkerHealth::Healthy => cap.healthy += 1,
                WorkerHealth::Degraded => cap.degraded += 1,
                WorkerHealth::Draining => cap.draining += 1,
                WorkerHealth::Offline => cap.offline += 1,
            }
            if w.effective_health(now, DEFAULT_HEARTBEAT_STALE_SECS)
                .accepts_work()
            {
                cap.free_slots += u64::from(w.free_slots());
                cap.total_slots += u64::from(w.max_concurrent);
            }
            if w.has_hardware_gpu() {
                cap.gpu_workers += 1;
            }
        }
        cap
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PoolCapacity {
    pub pool: String,
    pub workers: u64,
    pub healthy: u64,
    pub degraded: u64,
    pub draining: u64,
    pub offline: u64,
    pub gpu_workers: u64,
    pub free_slots: u64,
    pub total_slots: u64,
}

/// RM-1775 autoscaling signal: pure recommendation from queue
/// depth + projected completion; an actuator decides to act.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutoscaleInput {
    pub queued_tasks: u64,
    pub running_tasks: u64,
    pub free_slots: u64,
    pub total_slots: u64,
    pub avg_task_secs: u64,
    pub target_drain_secs: u64,
    pub min_workers: u32,
    pub max_workers: u32,
    pub current_workers: u32,
    pub slots_per_worker: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutoscaleAdvice {
    pub desired_workers: u32,
    pub projected_drain_secs: u64,
    pub scale_up: bool,
    pub scale_down: bool,
}
pub fn autoscale_advice(input: &AutoscaleInput) -> WResult<AutoscaleAdvice> {
    if input.slots_per_worker == 0 || input.max_workers < input.min_workers {
        return Err(invalid("slots_per_worker > 0 and max >= min required"));
    }
    let parallelism = input.total_slots.max(1);
    let projected = if input.avg_task_secs == 0 {
        0
    } else {
        (input.queued_tasks * input.avg_task_secs).div_ceil(parallelism)
    };
    let mut desired = input.current_workers;
    if input.queued_tasks > input.free_slots && projected > input.target_drain_secs {
        // Workers needed to drain within target.
        let needed_slots = if input.target_drain_secs == 0 || input.avg_task_secs == 0 {
            input.total_slots + input.queued_tasks
        } else {
            (input.queued_tasks * input.avg_task_secs).div_ceil(input.target_drain_secs)
        };
        desired = (needed_slots.div_ceil(u64::from(input.slots_per_worker))) as u32;
    } else if input.queued_tasks == 0 && input.running_tasks == 0 {
        desired = input.min_workers;
    }
    desired = desired.clamp(input.min_workers, input.max_workers);
    Ok(AutoscaleAdvice {
        desired_workers: desired,
        projected_drain_secs: projected,
        scale_up: desired > input.current_workers,
        scale_down: desired < input.current_workers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn worker(id: &str, gpu_score: u64) -> Worker {
        let mut w = Worker::new(
            id,
            "gpu-pool",
            vec!["render".into()],
            "1.0",
            "0.20.0",
            8,
            16384,
            2,
            1000,
        )
        .unwrap();
        w.codecs = vec!["h264".into(), "hevc".into()];
        w.gpus = vec![GpuDevice {
            name: "Vega 7".into(),
            vendor: "AMD".into(),
            driver_version: "26.0".into(),
            vram_mb: 4096,
            benchmark_score: gpu_score,
            software_fallback: false,
        }];
        w
    }
    #[test]
    fn registry_heartbeat_stale_and_drain() {
        let mut r = WorkerRegistry::new();
        r.register(worker("w1", 500)).unwrap();
        r.heartbeat("w1", 1, WorkerHealth::Healthy, 1010).unwrap();
        assert_eq!(r.workers["w1"].free_slots(), 1);
        assert_eq!(
            r.workers["w1"].effective_health(1010 + 1000, 90),
            WorkerHealth::Offline
        );
        r.drain("w1").unwrap();
        assert!(!r.workers["w1"].health.accepts_work());
        assert!(r.heartbeat("nope", 0, WorkerHealth::Healthy, 0).is_err());
    }
    #[test]
    fn reregistration_preserves_counters() {
        let mut r = WorkerRegistry::new();
        r.register(worker("w1", 500)).unwrap();
        r.record_outcome("w1", true).unwrap();
        r.register(worker("w1", 600)).unwrap();
        assert_eq!(r.workers["w1"].completed_tasks, 1);
        assert_eq!(r.workers["w1"].best_gpu_score(), 600);
    }
    #[test]
    fn matching_reasons_and_pick() {
        let mut r = WorkerRegistry::new();
        r.register(worker("slow", 100)).unwrap();
        r.register(worker("fast", 900)).unwrap();
        let req = ResourceRequest {
            requires_gpu: true,
            min_vram_mb: 2048,
            required_codecs: vec!["hevc".into()],
            min_engine_version: Some("0.19".into()),
            ..Default::default()
        };
        assert_eq!(r.pick(&req, "t", 1000).unwrap().worker_id, "fast");
        let hard = ResourceRequest {
            min_vram_mb: 999_999,
            requires_gpu: true,
            ..Default::default()
        };
        assert!(r.pick(&hard, "t", 1000).is_err());
        let verdict = match_worker(&r.workers["slow"], &hard, "t", 1000);
        assert!(!verdict.eligible && !verdict.reasons.is_empty());
    }
    #[test]
    fn software_fallback_is_explicit_and_ranked_last() {
        let mut sw = worker("sw", 50);
        sw.gpus = vec![GpuDevice {
            name: "llvmpipe".into(),
            vendor: "Mesa".into(),
            driver_version: "26".into(),
            vram_mb: 0,
            benchmark_score: 50,
            software_fallback: true,
        }];
        let mut r = WorkerRegistry::new();
        r.register(sw).unwrap();
        r.register(worker("hw", 100)).unwrap();
        let req = ResourceRequest {
            requires_gpu: true,
            allow_software_fallback: true,
            ..Default::default()
        };
        assert_eq!(r.pick(&req, "t", 1000).unwrap().worker_id, "hw");
        let v = match_worker(&r.workers["sw"], &req, "t", 1000);
        assert!(v.eligible && v.uses_software_fallback);
        let strict = ResourceRequest {
            requires_gpu: true,
            allow_software_fallback: false,
            ..Default::default()
        };
        assert!(!match_worker(&r.workers["sw"], &strict, "t", 1000).eligible);
    }
    #[test]
    fn tenant_scoped_worker_isolated() {
        let mut w = worker("w1", 100);
        w.tenant_scope = Some("tenant-a".into());
        let req = ResourceRequest::default();
        assert!(match_worker(&w, &req, "tenant-a", 1000).eligible);
        assert!(!match_worker(&w, &req, "tenant-b", 1000).eligible);
    }
    #[test]
    fn version_compare() {
        assert!(version_at_least("0.20.0", "0.19.9"));
        assert!(version_at_least("1.0", "1.0.0"));
        assert!(!version_at_least("0.9", "0.10"));
    }
    #[test]
    fn quotas_admit_acquire_release() {
        let mut q = QuotaBook::default();
        q.by_project.insert(
            "proj".into(),
            Quota {
                max_concurrent_jobs: 1,
                max_queued_jobs: 0,
                max_units_per_day: 100,
            },
        );
        q.acquire("proj", "alice", "pool", 60).unwrap();
        assert!(q.acquire("proj", "bob", "pool", 1).is_err()); // concurrent
        q.release("proj", "alice", "pool");
        assert!(q.acquire("proj", "alice", "pool", 41).is_err()); // daily units
        q.acquire("proj", "alice", "pool", 40).unwrap();
    }
    #[test]
    fn pool_capacity_counts() {
        let mut r = WorkerRegistry::new();
        r.register(worker("a", 100)).unwrap();
        r.register(worker("b", 100)).unwrap();
        r.drain("b").unwrap();
        let cap = r.pool_capacity("gpu-pool", 1000);
        assert_eq!(cap.workers, 2);
        assert_eq!(cap.healthy, 1);
        assert_eq!(cap.draining, 1);
        assert_eq!(cap.gpu_workers, 2);
        assert_eq!(cap.free_slots, 2);
    }
    #[test]
    fn autoscale_up_down_and_clamp() {
        let base = AutoscaleInput {
            queued_tasks: 100,
            running_tasks: 4,
            free_slots: 0,
            total_slots: 4,
            avg_task_secs: 60,
            target_drain_secs: 300,
            min_workers: 1,
            max_workers: 10,
            current_workers: 2,
            slots_per_worker: 2,
        };
        let advice = autoscale_advice(&base).unwrap();
        assert!(advice.scale_up);
        assert_eq!(advice.desired_workers, 10); // clamped
        assert_eq!(advice.projected_drain_secs, 1500);
        let idle = AutoscaleInput {
            queued_tasks: 0,
            running_tasks: 0,
            ..base
        };
        let advice = autoscale_advice(&idle).unwrap();
        assert!(advice.scale_down);
        assert_eq!(advice.desired_workers, 1);
    }
    #[test]
    fn invalid_worker_rejected() {
        assert!(Worker::new("", "p", vec![], "1", "1", 1, 1, 1, 0).is_err());
        assert!(Worker::new("w", "p", vec![], "1", "1", 0, 1, 1, 0).is_err());
        let bad_gpu = GpuDevice {
            name: "x".into(),
            vendor: "y".into(),
            driver_version: "1".into(),
            vram_mb: 0,
            benchmark_score: 0,
            software_fallback: false,
        };
        assert!(bad_gpu.validate().is_err());
    }
}
