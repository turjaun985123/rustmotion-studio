//! Write-all domain F, part 3: F09 web workers, F10 mobile
//! performance, F11 web accessibility, F12 security/CSP
//! (RM-7401..7600). New file only, unwired; integrator
//! declares `pub mod write_f_runtime;`. Pure injected-input
//! logic extending `pack_capability` / `pack_quality` /
//! `pack_embed` / `pack_xr`. Code-exists, unverified
//! (write-only phase; no local build, no CI, no counting).
//! Host proof owed: worker host wiring + benchmark, real
//! device/thermal matrix, screen-reader audit, CSP enforced
//! in served pages.

use crate::pack_capability::QualityTier;

// ----------------------------------------------------------------
// F09 Web workers (RM-7401..7450)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskKind {
    Parse,
    Simulate,
    Render,
    Encode,
    Thumbnail,
}

impl TaskKind {
    /// Stages that must stay on the main thread (DOM, audio
    /// clock) are refused by the pool, not silently rerouted.
    pub fn worker_eligible(self) -> bool {
        matches!(
            self,
            TaskKind::Parse | TaskKind::Simulate | TaskKind::Render | TaskKind::Thumbnail
        )
    }

    pub fn default_priority(self) -> u8 {
        match self {
            TaskKind::Render => 0,
            TaskKind::Parse => 1,
            TaskKind::Simulate => 2,
            TaskKind::Thumbnail => 3,
            TaskKind::Encode => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolTask {
    pub id: u64,
    pub kind: TaskKind,
    pub priority: u8,
    pub payload_bytes: u64,
    pub affinity: Option<usize>,
    pub deadline_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerSlot {
    pub id: usize,
    pub busy_with: Option<u64>,
    pub completed: u64,
    pub failed: u64,
    pub last_heartbeat_ms: u64,
}

/// Least-loaded pool scheduler (D32/D40): affinity pins a
/// task to a slot (warm caches), otherwise the slot with the
/// fewest completions wins; queue is bounded (backpressure).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerPool {
    pub slots: Vec<WorkerSlot>,
    pub queue: Vec<PoolTask>,
    pub queue_cap: usize,
}

impl WorkerPool {
    pub fn new(slot_count: usize, queue_cap: usize, now_ms: u64) -> WorkerPool {
        WorkerPool {
            slots: (0..slot_count)
                .map(|id| WorkerSlot {
                    id,
                    busy_with: None,
                    completed: 0,
                    failed: 0,
                    last_heartbeat_ms: now_ms,
                })
                .collect(),
            queue: Vec::new(),
            queue_cap,
        }
    }

    pub fn submit(&mut self, task: PoolTask) -> Result<(), &'static str> {
        if !task.kind.worker_eligible() {
            return Err("wf_worker_main_thread_only");
        }
        if self.queue.len() >= self.queue_cap {
            return Err("wf_worker_queue_full_backpressure");
        }
        self.queue.push(task);
        // Priority first, then FIFO by id (deterministic).
        self.queue
            .sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id)));
        Ok(())
    }

    /// Assign queued tasks to idle slots; returns
    /// (task_id, slot_id) pairs in assignment order.
    pub fn dispatch(&mut self) -> Vec<(u64, usize)> {
        let mut assigned = Vec::new();
        let mut remaining = Vec::new();
        for task in self.queue.drain(..) {
            let slot_id = match task.affinity {
                Some(want) => self
                    .slots
                    .iter()
                    .find(|s| s.id == want && s.busy_with.is_none())
                    .map(|s| s.id),
                None => self
                    .slots
                    .iter()
                    .filter(|s| s.busy_with.is_none())
                    .min_by_key(|s| (s.completed, s.id))
                    .map(|s| s.id),
            };
            match slot_id {
                Some(slot_id) => {
                    if let Some(slot) = self.slots.iter_mut().find(|s| s.id == slot_id) {
                        slot.busy_with = Some(task.id);
                    }
                    assigned.push((task.id, slot_id));
                }
                None => remaining.push(task),
            }
        }
        self.queue = remaining;
        assigned
    }

    pub fn finish(&mut self, slot_id: usize, ok: bool, now_ms: u64) -> Option<u64> {
        let slot = self.slots.iter_mut().find(|s| s.id == slot_id)?;
        let task = slot.busy_with.take()?;
        if ok {
            slot.completed += 1;
        } else {
            slot.failed += 1;
        }
        slot.last_heartbeat_ms = now_ms;
        Some(task)
    }

    pub fn cancel_queued(&mut self, task_id: u64) -> bool {
        let before = self.queue.len();
        self.queue.retain(|t| t.id != task_id);
        self.queue.len() != before
    }

    /// Slots whose heartbeat is stale are restart candidates;
    /// their in-flight task is reported for requeue (D18).
    pub fn stale_slots(&self, now_ms: u64, timeout_ms: u64) -> Vec<(usize, Option<u64>)> {
        self.slots
            .iter()
            .filter(|s| now_ms.saturating_sub(s.last_heartbeat_ms) > timeout_ms)
            .map(|s| (s.id, s.busy_with))
            .collect()
    }

    pub fn expired_tasks(&self, now_ms: u64) -> Vec<u64> {
        self.queue
            .iter()
            .filter(|t| t.deadline_ms.map(|d| now_ms > d).unwrap_or(false))
            .map(|t| t.id)
            .collect()
    }
}

/// Transferable ownership ledger (D13/D40): a transferred
/// ArrayBuffer is neutered on the sender; using it after
/// transfer, or transferring twice, is a typed error.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TransferLedger {
    pub owned: Vec<u64>,
    pub transferred_away: Vec<u64>,
}

impl TransferLedger {
    pub fn allocate(&mut self, buffer_id: u64) {
        if !self.owned.contains(&buffer_id) {
            self.owned.push(buffer_id);
        }
    }

    pub fn transfer(&mut self, buffer_id: u64) -> Result<(), &'static str> {
        if self.transferred_away.contains(&buffer_id) {
            return Err("wf_transfer_double");
        }
        if let Some(pos) = self.owned.iter().position(|b| *b == buffer_id) {
            self.owned.remove(pos);
            self.transferred_away.push(buffer_id);
            Ok(())
        } else {
            Err("wf_transfer_not_owned")
        }
    }

    pub fn usable(&self, buffer_id: u64) -> bool {
        self.owned.contains(&buffer_id)
    }
}

/// Restart policy (D18): exponential backoff with a cap and
/// a give-up that falls back to main-thread execution.
pub fn worker_restart_decision(restarts: u32, now_ms: u64, last_restart_ms: u64) -> &'static str {
    if restarts >= 3 {
        return "fallback_main_thread_named";
    }
    let backoff = 250u64 << restarts.min(4);
    if now_ms.saturating_sub(last_restart_ms) < backoff {
        "wait_backoff"
    } else {
        "restart_now"
    }
}

// ----------------------------------------------------------------
// F10 Mobile performance (RM-7451..7500)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobileProbe {
    pub device_memory_gib: f32,
    pub hardware_concurrency: u32,
    pub dpr: f32,
    pub screen_width_css: u32,
    pub save_data: bool,
    pub battery_fraction: Option<f32>,
    pub charging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceClass {
    Low,
    Mid,
    High,
}

pub fn classify_device(probe: &MobileProbe) -> DeviceClass {
    if probe.device_memory_gib <= 2.0 || probe.hardware_concurrency <= 4 {
        DeviceClass::Low
    } else if probe.device_memory_gib <= 4.0 || probe.hardware_concurrency <= 6 {
        DeviceClass::Mid
    } else {
        DeviceClass::High
    }
}

/// Starting quality + DPR cap per device class (D12/D35).
/// Save-data and low battery only ever lower the tier.
pub fn mobile_start_plan(probe: &MobileProbe) -> (QualityTier, f32, Vec<&'static str>) {
    let mut notes = Vec::new();
    let (mut tier, dpr_cap) = match classify_device(probe) {
        DeviceClass::Low => (QualityTier::Low, 1.5),
        DeviceClass::Mid => (QualityTier::Medium, 2.0),
        DeviceClass::High => (QualityTier::High, 3.0),
    };
    if probe.save_data {
        tier = tier.step_down();
        notes.push("save_data_lowered_tier");
    }
    if let Some(level) = probe.battery_fraction {
        if level < 0.2 && !probe.charging {
            tier = tier.step_down();
            notes.push("low_battery_lowered_tier");
        }
    }
    (tier, probe.dpr.min(dpr_cap), notes)
}

/// Thermal throttle ladder (D34): each thermal state caps
/// quality and frame rate; recovery requires a sustained
/// cool period (hysteresis, no oscillation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThermalLevel {
    Nominal,
    Fair,
    Serious,
    Critical,
}

pub fn thermal_cap(level: ThermalLevel) -> (QualityTier, u32) {
    match level {
        ThermalLevel::Nominal => (QualityTier::Ultra, 60),
        ThermalLevel::Fair => (QualityTier::High, 60),
        ThermalLevel::Serious => (QualityTier::Medium, 30),
        ThermalLevel::Critical => (QualityTier::Low, 24),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThermalGovernor {
    pub level: ThermalLevel,
    pub cool_since_ms: Option<u64>,
}

impl ThermalGovernor {
    pub fn new() -> ThermalGovernor {
        ThermalGovernor {
            level: ThermalLevel::Nominal,
            cool_since_ms: None,
        }
    }

    /// Feed a measured level; worsening applies instantly,
    /// improving applies only after `hysteresis_ms` cool.
    pub fn observe(&mut self, measured: ThermalLevel, now_ms: u64, hysteresis_ms: u64) {
        if measured > self.level {
            self.level = measured;
            self.cool_since_ms = None;
        } else if measured < self.level {
            match self.cool_since_ms {
                None => self.cool_since_ms = Some(now_ms),
                Some(since) if now_ms.saturating_sub(since) >= hysteresis_ms => {
                    self.level = measured;
                    self.cool_since_ms = None;
                }
                Some(_) => {}
            }
        } else {
            self.cool_since_ms = None;
        }
    }
}

impl Default for ThermalGovernor {
    fn default() -> Self {
        ThermalGovernor::new()
    }
}

/// Touch gesture recognizer (D30): tap, pan, pinch from raw
/// pointer samples; pinch reports scale about the centroid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerSample {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Tap { x: f32, y: f32 },
    Pan { dx: f32, dy: f32 },
    Pinch { scale: f32, cx: f32, cy: f32 },
    None,
}

pub fn recognize_gesture(start: &[PointerSample], end: &[PointerSample]) -> Gesture {
    match (start.len(), end.len()) {
        (1, 1) => {
            let dx = end[0].x - start[0].x;
            let dy = end[0].y - start[0].y;
            let dt = end[0].at_ms.saturating_sub(start[0].at_ms);
            if dx.abs() <= 8.0 && dy.abs() <= 8.0 && dt <= 300 {
                Gesture::Tap {
                    x: end[0].x,
                    y: end[0].y,
                }
            } else {
                Gesture::Pan { dx, dy }
            }
        }
        (2, 2) => {
            let dist = |a: &PointerSample, b: &PointerSample| {
                let dx = a.x - b.x;
                let dy = a.y - b.y;
                (dx * dx + dy * dy).sqrt()
            };
            let before = dist(&start[0], &start[1]);
            let after = dist(&end[0], &end[1]);
            if before <= 0.0 {
                return Gesture::None;
            }
            Gesture::Pinch {
                scale: after / before,
                cx: (end[0].x + end[1].x) / 2.0,
                cy: (end[0].y + end[1].y) / 2.0,
            }
        }
        _ => Gesture::None,
    }
}

/// Safe-area layout (D30): insets shrink the usable rect;
/// controls never render under a notch or gesture bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafeRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn safe_rect(
    viewport_w: u32,
    viewport_h: u32,
    top: u32,
    right: u32,
    bottom: u32,
    left: u32,
) -> SafeRect {
    SafeRect {
        x: left,
        y: top,
        width: viewport_w.saturating_sub(left + right),
        height: viewport_h.saturating_sub(top + bottom),
    }
}

// ----------------------------------------------------------------
// F11 Web accessibility (RM-7501..7550)
// ----------------------------------------------------------------

/// Focus trap order (D17): Tab cycles inside the dialog,
/// Shift+Tab wraps backwards, disabled/hidden items skip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusItem {
    pub id: String,
    pub disabled: bool,
    pub hidden: bool,
}

pub fn focus_order(items: &[FocusItem]) -> Vec<String> {
    items
        .iter()
        .filter(|i| !i.disabled && !i.hidden)
        .map(|i| i.id.clone())
        .collect()
}

pub fn next_focus(items: &[FocusItem], current: Option<&str>, backwards: bool) -> Option<String> {
    let order = focus_order(items);
    if order.is_empty() {
        return None;
    }
    let pos = current.and_then(|c| order.iter().position(|id| id == c));
    match pos {
        None => {
            if backwards {
                order.last().cloned()
            } else {
                order.first().cloned()
            }
        }
        Some(i) => {
            let next = if backwards {
                if i == 0 {
                    order.len() - 1
                } else {
                    i - 1
                }
            } else {
                (i + 1) % order.len()
            };
            Some(order[next].clone())
        }
    }
}

/// Live-region announcer (D17): polite messages queue and
/// dedupe, assertive messages preempt; a burst collapses to
/// the latest state instead of flooding the screen reader.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Announcer {
    pub polite_queue: Vec<String>,
    pub assertive: Option<String>,
    pub last_announced: Option<String>,
}

impl Announcer {
    pub fn announce_polite(&mut self, message: &str) {
        if self.last_announced.as_deref() == Some(message) {
            return;
        }
        if !self.polite_queue.iter().any(|m| m == message) {
            self.polite_queue.push(message.to_string());
        }
        // Keep only the newest few; stale progress is noise.
        while self.polite_queue.len() > 3 {
            self.polite_queue.remove(0);
        }
    }

    pub fn announce_assertive(&mut self, message: &str) {
        self.assertive = Some(message.to_string());
        self.polite_queue.clear();
    }

    pub fn take_next(&mut self) -> Option<String> {
        if let Some(message) = self.assertive.take() {
            self.last_announced = Some(message.clone());
            return Some(message);
        }
        if self.polite_queue.is_empty() {
            return None;
        }
        let message = self.polite_queue.remove(0);
        self.last_announced = Some(message.clone());
        Some(message)
    }
}

/// Keyboard shortcut conflict audit (D17/D09): same chord
/// bound twice in overlapping scopes is a conflict; browser
/// reserved chords are refused outright.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub chord: String,
    pub action: String,
    pub scope: String,
}

pub fn shortcut_conflicts(shortcuts: &[Shortcut]) -> Vec<String> {
    let reserved = ["ctrl+t", "ctrl+w", "ctrl+n", "ctrl+shift+t"];
    let mut problems = Vec::new();
    for (i, a) in shortcuts.iter().enumerate() {
        if reserved.contains(&a.chord.as_str()) {
            problems.push(format!("reserved:{}", a.chord));
        }
        for b in shortcuts.iter().skip(i + 1) {
            if a.chord == b.chord
                && (a.scope == b.scope || a.scope == "global" || b.scope == "global")
            {
                problems.push(format!("conflict:{}:{}:{}", a.chord, a.action, b.action));
            }
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

/// Reduced-motion / reduced-data policy (D17/D34): which
/// animations become instant, which media stops autoplaying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionPolicy {
    pub transition_ms: u32,
    pub autoplay: bool,
    pub parallax: bool,
    pub camera_shake: bool,
}

pub fn motion_policy(prefers_reduced_motion: bool, save_data: bool) -> MotionPolicy {
    if prefers_reduced_motion {
        MotionPolicy {
            transition_ms: 0,
            autoplay: false,
            parallax: false,
            camera_shake: false,
        }
    } else if save_data {
        MotionPolicy {
            transition_ms: 120,
            autoplay: false,
            parallax: true,
            camera_shake: true,
        }
    } else {
        MotionPolicy {
            transition_ms: 240,
            autoplay: true,
            parallax: true,
            camera_shake: true,
        }
    }
}

/// Screen-reader scene summary (D17): a deterministic text
/// description of what is on screen at a frame — title,
/// caption, visible named objects in reading order.
pub fn scene_summary(
    title: &str,
    caption: Option<&str>,
    visible_objects: &[String],
    position_ms: u64,
    duration_ms: u64,
) -> String {
    let mut parts = vec![format!("{title}.")];
    if duration_ms > 0 {
        parts.push(format!(
            "{} of {} seconds.",
            position_ms / 1000,
            duration_ms / 1000
        ));
    }
    if let Some(caption) = caption {
        if !caption.is_empty() {
            parts.push(format!("Caption: {caption}"));
        }
    }
    if !visible_objects.is_empty() {
        parts.push(format!("Visible: {}.", visible_objects.join(", ")));
    }
    parts.join(" ")
}

/// Caption style contrast gate (D17): caption text must meet
/// WCAG AA over its background box; returns the ratio and
/// whether it passes for normal text.
pub fn caption_contrast_ok(fg_luminance: f32, bg_luminance: f32) -> (f32, bool) {
    let (light, dark) = if fg_luminance >= bg_luminance {
        (fg_luminance, bg_luminance)
    } else {
        (bg_luminance, fg_luminance)
    };
    let ratio = (light + 0.05) / (dark + 0.05);
    (ratio, ratio >= 4.5)
}

// ----------------------------------------------------------------
// F12 Security and CSP (RM-7551..7600)
// ----------------------------------------------------------------

/// Origin allowlist matching (D14): exact origins plus
/// single-label subdomain wildcards (`https://*.example.com`
/// matches `https://app.example.com`, never the apex, never
/// a deeper nest, never another scheme).
pub fn origin_allowed(origin: &str, allowlist: &[&str]) -> bool {
    for pattern in allowlist {
        if *pattern == origin {
            return true;
        }
        if let Some(rest) = pattern.strip_prefix("https://*.") {
            if let Some(host) = origin.strip_prefix("https://") {
                if let Some(label) = host.strip_suffix(&format!(".{rest}")) {
                    if !label.is_empty() && !label.contains('.') && !label.contains('/') {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// CSP violation report parsing (D14/D16): extract the
/// blocked URI's origin only — full URLs can carry tokens
/// and are never logged (D44).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CspViolation {
    pub directive: String,
    pub blocked_origin: String,
    pub disposition: String,
}

pub fn parse_csp_violation(directive: &str, blocked_uri: &str, disposition: &str) -> CspViolation {
    let blocked_origin = match blocked_uri.find("://") {
        Some(idx) => {
            let rest = &blocked_uri[idx + 3..];
            let host = rest.split('/').next().unwrap_or("");
            format!("{}://{}", &blocked_uri[..idx], host)
        }
        None => blocked_uri
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("inline")
            .to_string(),
    };
    CspViolation {
        directive: directive.to_string(),
        blocked_origin,
        disposition: disposition.to_string(),
    }
}

/// Capability grant ledger (D14/D38): grants expire, can be
/// revoked, and destructive capabilities need a fresh grant
/// per use (no standing permission).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityGrant {
    pub capability: String,
    pub granted_at_ms: u64,
    pub expires_at_ms: u64,
    pub revoked: bool,
    pub single_use: bool,
    pub used: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GrantLedger {
    pub grants: Vec<CapabilityGrant>,
}

impl GrantLedger {
    pub fn grant(&mut self, capability: &str, now_ms: u64, ttl_ms: u64, single_use: bool) {
        self.grants.push(CapabilityGrant {
            capability: capability.to_string(),
            granted_at_ms: now_ms,
            expires_at_ms: now_ms + ttl_ms,
            revoked: false,
            single_use,
            used: false,
        });
    }

    pub fn revoke(&mut self, capability: &str) -> usize {
        let mut count = 0;
        for grant in self.grants.iter_mut() {
            if grant.capability == capability && !grant.revoked {
                grant.revoked = true;
                count += 1;
            }
        }
        count
    }

    pub fn check_and_use(&mut self, capability: &str, now_ms: u64) -> Result<(), &'static str> {
        for grant in self.grants.iter_mut() {
            if grant.capability != capability {
                continue;
            }
            if grant.revoked {
                continue;
            }
            if now_ms >= grant.expires_at_ms {
                continue;
            }
            if grant.single_use && grant.used {
                continue;
            }
            grant.used = true;
            return Ok(());
        }
        Err("wf_capability_not_granted")
    }
}

/// Sandbox token audit (D14): `allow-scripts` +
/// `allow-same-origin` together defeat the sandbox for
/// same-origin embeds and are flagged, never shipped.
pub fn sandbox_audit(tokens: &[&str], same_origin_embed: bool) -> Vec<&'static str> {
    let mut problems = Vec::new();
    let has = |t: &str| tokens.contains(&t);
    if same_origin_embed && has("allow-scripts") && has("allow-same-origin") {
        problems.push("wf_sandbox_escape_same_origin");
    }
    if has("allow-top-navigation") {
        problems.push("wf_sandbox_top_navigation");
    }
    if has("allow-popups-to-escape-sandbox") {
        problems.push("wf_sandbox_popup_escape");
    }
    problems
}

/// Token-bucket rate limiter (D14/D37): per-origin command
/// budget; refill is time-based and deterministic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RateLimiter {
    pub capacity: f64,
    pub refill_per_ms: f64,
    pub tokens: f64,
    pub last_ms: u64,
}

impl RateLimiter {
    pub fn new(capacity: f64, refill_per_second: f64, now_ms: u64) -> RateLimiter {
        RateLimiter {
            capacity,
            refill_per_ms: refill_per_second / 1000.0,
            tokens: capacity,
            last_ms: now_ms,
        }
    }

    pub fn try_take(&mut self, now_ms: u64, cost: f64) -> bool {
        let elapsed = now_ms.saturating_sub(self.last_ms) as f64;
        self.tokens = (self.tokens + elapsed * self.refill_per_ms).min(self.capacity);
        self.last_ms = now_ms;
        if self.tokens >= cost {
            self.tokens -= cost;
            true
        } else {
            false
        }
    }

    pub fn retry_after_ms(&self, cost: f64) -> u64 {
        if self.tokens >= cost || self.refill_per_ms <= 0.0 {
            return 0;
        }
        ((cost - self.tokens) / self.refill_per_ms).ceil() as u64
    }
}

/// Trusted-types style sink policy (D14): HTML sinks accept
/// only values produced by a named policy; raw strings are
/// refused at the boundary model.
pub fn html_sink_allowed(source: &str) -> bool {
    matches!(
        source,
        "policy:rustmotion-sanitize" | "policy:caption-escape"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_dispatches_by_priority_and_affinity() {
        let mut pool = WorkerPool::new(2, 8, 0);
        pool.submit(PoolTask {
            id: 1,
            kind: TaskKind::Thumbnail,
            priority: 3,
            payload_bytes: 10,
            affinity: None,
            deadline_ms: None,
        })
        .expect("submit");
        pool.submit(PoolTask {
            id: 2,
            kind: TaskKind::Render,
            priority: 0,
            payload_bytes: 10,
            affinity: Some(1),
            deadline_ms: None,
        })
        .expect("submit");
        let assigned = pool.dispatch();
        assert!(assigned.contains(&(2, 1)));
        assert!(pool
            .submit(PoolTask {
                id: 3,
                kind: TaskKind::Encode,
                priority: 4,
                payload_bytes: 1,
                affinity: None,
                deadline_ms: None,
            })
            .is_err());
    }

    #[test]
    fn transfer_ledger_rejects_double_transfer() {
        let mut ledger = TransferLedger::default();
        ledger.allocate(7);
        ledger.transfer(7).expect("first");
        assert!(ledger.transfer(7).is_err());
        assert!(!ledger.usable(7));
    }

    #[test]
    fn mobile_plan_and_thermal_hysteresis() {
        let probe = MobileProbe {
            device_memory_gib: 2.0,
            hardware_concurrency: 4,
            dpr: 3.0,
            screen_width_css: 390,
            save_data: false,
            battery_fraction: Some(0.1),
            charging: false,
        };
        let (tier, dpr_cap, notes) = mobile_start_plan(&probe);
        assert_eq!(tier, QualityTier::Low.step_down());
        assert_eq!(dpr_cap, 1.5);
        assert_eq!(notes.len(), 1);
        let mut governor = ThermalGovernor::new();
        governor.observe(ThermalLevel::Serious, 0, 10_000);
        assert_eq!(governor.level, ThermalLevel::Serious);
        governor.observe(ThermalLevel::Nominal, 1_000, 10_000);
        assert_eq!(governor.level, ThermalLevel::Serious);
        governor.observe(ThermalLevel::Nominal, 11_000, 10_000);
        assert_eq!(governor.level, ThermalLevel::Nominal);
    }

    #[test]
    fn gesture_and_focus_and_announcer() {
        let start = [PointerSample {
            id: 1,
            x: 10.0,
            y: 10.0,
            at_ms: 0,
        }];
        let end = [PointerSample {
            id: 1,
            x: 12.0,
            y: 11.0,
            at_ms: 100,
        }];
        assert!(matches!(
            recognize_gesture(&start, &end),
            Gesture::Tap { .. }
        ));
        let items = vec![
            FocusItem {
                id: "play".into(),
                disabled: false,
                hidden: false,
            },
            FocusItem {
                id: "seek".into(),
                disabled: true,
                hidden: false,
            },
            FocusItem {
                id: "captions".into(),
                disabled: false,
                hidden: false,
            },
        ];
        assert_eq!(
            next_focus(&items, Some("play"), false),
            Some("captions".into())
        );
        assert_eq!(
            next_focus(&items, Some("captions"), false),
            Some("play".into())
        );
        let mut announcer = Announcer::default();
        announcer.announce_polite("loading");
        announcer.announce_polite("loading");
        assert_eq!(announcer.take_next(), Some("loading".into()));
    }

    #[test]
    fn security_boundaries() {
        assert!(origin_allowed(
            "https://app.example.com",
            &["https://*.example.com"]
        ));
        assert!(!origin_allowed(
            "https://example.com",
            &["https://*.example.com"]
        ));
        assert!(!origin_allowed(
            "https://a.b.example.com",
            &["https://*.example.com"]
        ));
        let violation = parse_csp_violation(
            "script-src",
            "https://cdn.example.com/x.js?token=secret",
            "enforce",
        );
        assert_eq!(violation.blocked_origin, "https://cdn.example.com");
        let mut ledger = GrantLedger::default();
        ledger.grant("camera", 0, 1000, true);
        ledger.check_and_use("camera", 10).expect("first use");
        assert!(ledger.check_and_use("camera", 20).is_err());
        assert_eq!(
            sandbox_audit(&["allow-scripts", "allow-same-origin"], true),
            vec!["wf_sandbox_escape_same_origin"]
        );
    }
}
