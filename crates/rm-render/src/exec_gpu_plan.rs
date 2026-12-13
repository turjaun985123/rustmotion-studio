//! Render-pack GPU consumption planning (Phase C; Plan 3
//! C10/C11/C14/C19 execution leg, RM-1804/RM-1807/RM-1829/
//! RM-1830).
//!
//! Turns a declared pass list (the `pack_graph` planning
//! layer's output shape) into the concrete submission plan
//! the wgpu renderer consumes: transient-resource slot
//! reuse by lifetime, barrier inference between passes,
//! timestamp-query slot allocation with an honest
//! unsupported fallback, a readback staging ring, and
//! budget verdicts against device caps. Pure planning —
//! no wgpu types, no GPU numbers claimed; real-device
//! proof stays with the user's Vega 7 PC.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceAccess {
    Read,
    Write,
    ReadWrite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassDecl {
    pub name: String,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub draw_calls: u32,
}

impl PassDecl {
    pub fn new(name: &str, reads: &[&str], writes: &[&str], draw_calls: u32) -> Self {
        Self {
            name: name.to_string(),
            reads: reads.iter().map(|s| s.to_string()).collect(),
            writes: writes.iter().map(|s| s.to_string()).collect(),
            draw_calls,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceDecl {
    pub name: String,
    pub bytes: u64,
    /// Imported resources (swapchain, history buffers) are
    /// never aliased into transient slots.
    pub imported: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrierKind {
    ReadAfterWrite,
    WriteAfterRead,
    WriteAfterWrite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Barrier {
    pub resource: String,
    pub before_pass: usize,
    pub kind: BarrierKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotAssignment {
    pub resource: String,
    pub slot: usize,
    pub bytes: u64,
    pub first_use: usize,
    pub last_use: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Invalid(String),
    UnknownResource(String),
    ReadBeforeWrite(String),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::UnknownResource(m) => write!(f, "unknown resource: {m}"),
            Self::ReadBeforeWrite(m) => write!(f, "read before write: {m}"),
        }
    }
}
impl std::error::Error for PlanError {}
pub type GResult<T> = Result<T, PlanError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuPlan {
    pub pass_order: Vec<String>,
    pub barriers: Vec<Barrier>,
    pub slots: Vec<SlotAssignment>,
    /// Sum of slot sizes (max resource per slot), the
    /// transient memory the renderer must actually allocate.
    pub transient_bytes: u64,
    /// Sum without aliasing, for the saving report.
    pub unaliased_bytes: u64,
    pub total_draw_calls: u64,
}

/// Validate + plan a pass list in declared order. Imported
/// resources may be read before any pass writes them (they
/// arrive with contents); transient resources may not.
pub fn plan_gpu_consumption(passes: &[PassDecl], resources: &[ResourceDecl]) -> GResult<GpuPlan> {
    if passes.is_empty() {
        return Err(PlanError::Invalid(
            "pass list must not be empty".to_string(),
        ));
    }
    let mut by_name: BTreeMap<&str, &ResourceDecl> = BTreeMap::new();
    for resource in resources {
        if resource.name.trim().is_empty() {
            return Err(PlanError::Invalid(
                "resource name must not be empty".to_string(),
            ));
        }
        if by_name.insert(resource.name.as_str(), resource).is_some() {
            return Err(PlanError::Invalid(format!(
                "duplicate resource {}",
                resource.name
            )));
        }
    }
    let mut written: BTreeMap<&str, bool> = resources
        .iter()
        .map(|r| (r.name.as_str(), r.imported))
        .collect();
    let mut last_access: BTreeMap<&str, ResourceAccess> = BTreeMap::new();
    let mut barriers = Vec::new();
    let mut first_use: BTreeMap<&str, usize> = BTreeMap::new();
    let mut last_use: BTreeMap<&str, usize> = BTreeMap::new();
    let mut total_draw_calls = 0u64;

    for (index, pass) in passes.iter().enumerate() {
        if pass.name.trim().is_empty() {
            return Err(PlanError::Invalid(
                "pass name must not be empty".to_string(),
            ));
        }
        total_draw_calls += u64::from(pass.draw_calls);
        for read in &pass.reads {
            if !by_name.contains_key(read.as_str()) {
                return Err(PlanError::UnknownResource(read.clone()));
            };
            if !written[read.as_str()] {
                return Err(PlanError::ReadBeforeWrite(format!(
                    "{} reads {read} before any pass writes it",
                    pass.name
                )));
            }
            if last_access.get(read.as_str()) == Some(&ResourceAccess::Write) {
                barriers.push(Barrier {
                    resource: read.clone(),
                    before_pass: index,
                    kind: BarrierKind::ReadAfterWrite,
                });
            }
            first_use.entry(read.as_str()).or_insert(index);
            last_use.insert(read.as_str(), index);
            last_access.insert(read.as_str(), ResourceAccess::Read);
        }
        for write in &pass.writes {
            if !by_name.contains_key(write.as_str()) {
                return Err(PlanError::UnknownResource(write.clone()));
            }
            match last_access.get(write.as_str()) {
                Some(ResourceAccess::Read) => barriers.push(Barrier {
                    resource: write.clone(),
                    before_pass: index,
                    kind: BarrierKind::WriteAfterRead,
                }),
                Some(ResourceAccess::Write) => barriers.push(Barrier {
                    resource: write.clone(),
                    before_pass: index,
                    kind: BarrierKind::WriteAfterWrite,
                }),
                _ => {}
            }
            first_use.entry(write.as_str()).or_insert(index);
            last_use.insert(write.as_str(), index);
            last_access.insert(write.as_str(), ResourceAccess::Write);
            written.insert(write.as_str(), true);
        }
    }

    // Transient slot reuse: greedy interval colouring over
    // [first_use, last_use]; a slot frees when its occupant's
    // last use is strictly before the next first use.
    let mut transients: Vec<&ResourceDecl> = resources
        .iter()
        .filter(|r| !r.imported && first_use.contains_key(r.name.as_str()))
        .collect();
    transients.sort_by(|a, b| {
        first_use[a.name.as_str()]
            .cmp(&first_use[b.name.as_str()])
            .then_with(|| a.name.cmp(&b.name))
    });
    let mut slot_free_at: Vec<usize> = Vec::new(); // last_use of occupant
    let mut slot_bytes: Vec<u64> = Vec::new();
    let mut slots = Vec::new();
    for resource in &transients {
        let first = first_use[resource.name.as_str()];
        let last = last_use[resource.name.as_str()];
        let slot = match slot_free_at.iter().position(|free| *free < first) {
            Some(existing) => existing,
            None => {
                slot_free_at.push(0);
                slot_bytes.push(0);
                slot_free_at.len() - 1
            }
        };
        slot_free_at[slot] = last;
        slot_bytes[slot] = slot_bytes[slot].max(resource.bytes);
        slots.push(SlotAssignment {
            resource: resource.name.clone(),
            slot,
            bytes: resource.bytes,
            first_use: first,
            last_use: last,
        });
    }
    slots.sort_by(|a, b| a.resource.cmp(&b.resource));

    Ok(GpuPlan {
        pass_order: passes.iter().map(|p| p.name.clone()).collect(),
        barriers,
        slots,
        transient_bytes: slot_bytes.iter().sum(),
        unaliased_bytes: transients.iter().map(|r| r.bytes).sum(),
        total_draw_calls,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceCaps {
    pub max_transient_bytes: u64,
    pub max_draw_calls: u64,
    pub max_passes: usize,
    pub timestamp_queries: bool,
    pub max_timestamp_slots: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetVerdict {
    pub within_budget: bool,
    pub violations: Vec<String>,
    /// Named downgrades the renderer should apply instead
    /// of failing the frame outright.
    pub downgrades: Vec<String>,
}

pub fn budget_verdict(plan: &GpuPlan, caps: &DeviceCaps) -> BudgetVerdict {
    let mut violations = Vec::new();
    let mut downgrades = Vec::new();
    if plan.transient_bytes > caps.max_transient_bytes {
        violations.push(format!(
            "transient memory {} over cap {}",
            plan.transient_bytes, caps.max_transient_bytes
        ));
        downgrades.push("reduce transient resolution scale".to_string());
    }
    if plan.total_draw_calls > caps.max_draw_calls {
        violations.push(format!(
            "draw calls {} over cap {}",
            plan.total_draw_calls, caps.max_draw_calls
        ));
        downgrades.push("merge instanced batches".to_string());
    }
    if plan.pass_order.len() > caps.max_passes {
        violations.push(format!(
            "{} passes over cap {}",
            plan.pass_order.len(),
            caps.max_passes
        ));
        downgrades.push("disable optional post passes".to_string());
    }
    BudgetVerdict {
        within_budget: violations.is_empty(),
        violations,
        downgrades,
    }
}

/// Timestamp-query slot allocation: two slots per pass
/// (begin/end) until the device cap; passes past the cap
/// are reported unmeasured, never silently given fake
/// timings. Unsupported devices measure nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimestampPlan {
    pub measured_passes: Vec<String>,
    pub unmeasured_passes: Vec<String>,
    pub slots_used: usize,
    pub supported: bool,
}

pub fn plan_timestamps(pass_names: &[String], caps: &DeviceCaps) -> TimestampPlan {
    if !caps.timestamp_queries {
        return TimestampPlan {
            measured_passes: Vec::new(),
            unmeasured_passes: pass_names.to_vec(),
            slots_used: 0,
            supported: false,
        };
    }
    let max_measured = caps.max_timestamp_slots / 2;
    let measured: Vec<String> = pass_names.iter().take(max_measured).cloned().collect();
    let unmeasured: Vec<String> = pass_names.iter().skip(max_measured).cloned().collect();
    TimestampPlan {
        slots_used: measured.len() * 2,
        measured_passes: measured,
        unmeasured_passes: unmeasured,
        supported: true,
    }
}

/// Readback staging ring: fixed slots cycled so a frame's
/// readback never waits on the previous frame's mapping
/// unless every slot is still in flight (then the caller
/// drops the readback instead of stalling the GPU queue).
#[derive(Debug, Clone)]
pub struct StagingRing {
    slots: Vec<bool>, // in flight?
    cursor: usize,
    dropped: u64,
}

impl StagingRing {
    pub fn new(slot_count: usize) -> Self {
        Self {
            slots: vec![false; slot_count.clamp(1, 16)],
            cursor: 0,
            dropped: 0,
        }
    }

    pub fn acquire(&mut self) -> Option<usize> {
        for offset in 0..self.slots.len() {
            let index = (self.cursor + offset) % self.slots.len();
            if !self.slots[index] {
                self.slots[index] = true;
                self.cursor = (index + 1) % self.slots.len();
                return Some(index);
            }
        }
        self.dropped += 1;
        None
    }

    pub fn release(&mut self, slot: usize) {
        if let Some(in_flight) = self.slots.get_mut(slot) {
            *in_flight = false;
        }
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn in_flight(&self) -> usize {
        self.slots.iter().filter(|s| **s).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> (Vec<PassDecl>, Vec<ResourceDecl>) {
        let passes = vec![
            PassDecl::new("shadow", &["scene"], &["shadow_map"], 40),
            PassDecl::new("main", &["scene", "shadow_map"], &["hdr"], 120),
            PassDecl::new("bloom", &["hdr"], &["bloom_tex"], 6),
            PassDecl::new("composite", &["hdr", "bloom_tex"], &["swapchain"], 1),
        ];
        let resources = vec![
            ResourceDecl {
                name: "scene".to_string(),
                bytes: 0,
                imported: true,
            },
            ResourceDecl {
                name: "shadow_map".to_string(),
                bytes: 4_000_000,
                imported: false,
            },
            ResourceDecl {
                name: "hdr".to_string(),
                bytes: 16_000_000,
                imported: false,
            },
            ResourceDecl {
                name: "bloom_tex".to_string(),
                bytes: 4_000_000,
                imported: false,
            },
            ResourceDecl {
                name: "swapchain".to_string(),
                bytes: 8_000_000,
                imported: true,
            },
        ];
        (passes, resources)
    }

    #[test]
    fn plan_barriers_slots_and_totals() {
        let (passes, resources) = scene();
        let plan = plan_gpu_consumption(&passes, &resources).unwrap();
        assert_eq!(plan.pass_order.len(), 4);
        assert_eq!(plan.total_draw_calls, 167);
        // shadow_map written then read; hdr written/read twice.
        assert!(plan
            .barriers
            .iter()
            .any(|b| b.resource == "shadow_map" && b.kind == BarrierKind::ReadAfterWrite));
        // shadow_map (uses 0..1) and bloom_tex (2..3) share a slot.
        let shadow = plan
            .slots
            .iter()
            .find(|s| s.resource == "shadow_map")
            .unwrap();
        let bloom = plan
            .slots
            .iter()
            .find(|s| s.resource == "bloom_tex")
            .unwrap();
        assert_eq!(shadow.slot, bloom.slot);
        assert_eq!(plan.unaliased_bytes, 24_000_000);
        assert_eq!(plan.transient_bytes, 20_000_000);
        // Imported resources never get transient slots.
        assert!(!plan.slots.iter().any(|s| s.resource == "swapchain"));
    }

    #[test]
    fn read_before_write_and_unknown_refused() {
        let passes = vec![PassDecl::new("main", &["hdr"], &["out"], 1)];
        let resources = vec![
            ResourceDecl {
                name: "hdr".to_string(),
                bytes: 1,
                imported: false,
            },
            ResourceDecl {
                name: "out".to_string(),
                bytes: 1,
                imported: true,
            },
        ];
        assert!(matches!(
            plan_gpu_consumption(&passes, &resources),
            Err(PlanError::ReadBeforeWrite(_))
        ));
        let passes = vec![PassDecl::new("main", &["ghost"], &["out"], 1)];
        assert!(matches!(
            plan_gpu_consumption(&passes, &resources),
            Err(PlanError::UnknownResource(_))
        ));
        assert!(plan_gpu_consumption(&[], &resources).is_err());
    }

    #[test]
    fn budget_verdict_names_violations_and_downgrades() {
        let (passes, resources) = scene();
        let plan = plan_gpu_consumption(&passes, &resources).unwrap();
        let caps = DeviceCaps {
            max_transient_bytes: 10_000_000,
            max_draw_calls: 100,
            max_passes: 8,
            timestamp_queries: true,
            max_timestamp_slots: 4,
        };
        let verdict = budget_verdict(&plan, &caps);
        assert!(!verdict.within_budget);
        assert_eq!(verdict.violations.len(), 2);
        assert_eq!(verdict.downgrades.len(), 2);
        let roomy = DeviceCaps {
            max_transient_bytes: u64::MAX,
            max_draw_calls: u64::MAX,
            max_passes: 64,
            ..caps
        };
        assert!(budget_verdict(&plan, &roomy).within_budget);
    }

    #[test]
    fn timestamp_plan_caps_and_unsupported_honesty() {
        let names: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        let caps = DeviceCaps {
            max_transient_bytes: 0,
            max_draw_calls: 0,
            max_passes: 0,
            timestamp_queries: true,
            max_timestamp_slots: 4,
        };
        let plan = plan_timestamps(&names, &caps);
        assert_eq!(plan.measured_passes.len(), 2);
        assert_eq!(plan.unmeasured_passes, vec!["c".to_string()]);
        assert_eq!(plan.slots_used, 4);
        let unsupported = plan_timestamps(
            &names,
            &DeviceCaps {
                timestamp_queries: false,
                ..caps
            },
        );
        assert!(!unsupported.supported);
        assert!(unsupported.measured_passes.is_empty());
        assert_eq!(unsupported.unmeasured_passes.len(), 3);
    }

    #[test]
    fn staging_ring_cycles_and_drops_when_full() {
        let mut ring = StagingRing::new(2);
        assert_eq!(ring.acquire(), Some(0));
        assert_eq!(ring.acquire(), Some(1));
        assert_eq!(ring.acquire(), None);
        assert_eq!(ring.dropped(), 1);
        ring.release(0);
        assert_eq!(ring.acquire(), Some(0));
        assert_eq!(ring.in_flight(), 2);
    }
}
