//! Mega pack (Plan 3 domain F): XR/WebXR pose & input models,
//! worker task scheduling, live-streaming latency model.
//! Pure math/state only — NO device claim: nothing here proves
//! a headset, controller, or WebXR session works. Covers F16
//! XR/WebXR, F09 web workers, F18 live streaming.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub fn plus(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: self.x + o.x,
            y: self.y + o.y,
            z: self.z + o.z,
        }
    }
    pub fn minus(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: self.x - o.x,
            y: self.y - o.y,
            z: self.z - o.z,
        }
    }
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3 {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalized(self) -> Vec3 {
        let l = self.length();
        if l == 0.0 {
            Vec3::ZERO
        } else {
            self.scale(1.0 / l)
        }
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self.plus(o.minus(self).scale(t.clamp(0.0, 1.0)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const IDENTITY: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };
    pub fn normalized(self) -> Quat {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if l == 0.0 {
            Quat::IDENTITY
        } else {
            Quat {
                x: self.x / l,
                y: self.y / l,
                z: self.z / l,
                w: self.w / l,
            }
        }
    }
    pub fn dot(self, o: Quat) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    /// Shortest-path spherical interpolation.
    pub fn slerp(self, o: Quat, t: f32) -> Quat {
        let a = self.normalized();
        let mut b = o.normalized();
        let mut dot = a.dot(b);
        if dot < 0.0 {
            b = Quat {
                x: -b.x,
                y: -b.y,
                z: -b.z,
                w: -b.w,
            };
            dot = -dot;
        }
        let t = t.clamp(0.0, 1.0);
        if dot > 0.9995 {
            return Quat {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
                z: a.z + (b.z - a.z) * t,
                w: a.w + (b.w - a.w) * t,
            }
            .normalized();
        }
        let theta = dot.clamp(-1.0, 1.0).acos();
        let sin_theta = theta.sin();
        let wa = ((1.0 - t) * theta).sin() / sin_theta;
        let wb = (t * theta).sin() / sin_theta;
        Quat {
            x: a.x * wa + b.x * wb,
            y: a.y * wa + b.y * wb,
            z: a.z * wa + b.z * wb,
            w: a.w * wa + b.w * wb,
        }
    }
    /// Rotate a vector by this quaternion.
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let q = self.normalized();
        let u = Vec3 {
            x: q.x,
            y: q.y,
            z: q.z,
        };
        // v' = v + 2 * cross(u, cross(u, v) + w*v)
        let cross = |a: Vec3, b: Vec3| Vec3 {
            x: a.y * b.z - a.z * b.y,
            y: a.z * b.x - a.x * b.z,
            z: a.x * b.y - a.y * b.x,
        };
        let inner = cross(u, v).plus(v.scale(q.w));
        v.plus(cross(u, inner).scale(2.0))
    }
}

/// One tracked pose sample (head or controller), injected time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub position: Vec3,
    pub orientation: Quat,
    pub at_ms: u64,
    pub tracked: bool,
}

impl Pose {
    pub fn lerp(&self, other: &Pose, t: f32) -> Pose {
        Pose {
            position: self.position.lerp(other.position, t),
            orientation: self.orientation.slerp(other.orientation, t),
            at_ms: other.at_ms,
            tracked: self.tracked && other.tracked,
        }
    }
    /// Linear velocity estimate between two samples (m/s).
    pub fn velocity_to(&self, other: &Pose) -> Vec3 {
        let dt = other.at_ms.saturating_sub(self.at_ms);
        if dt == 0 {
            return Vec3::ZERO;
        }
        other
            .position
            .minus(self.position)
            .scale(1000.0 / dt as f32)
    }
    /// Forward direction (-Z convention) in world space.
    pub fn forward(&self) -> Vec3 {
        self.orientation.rotate(Vec3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        })
    }
}

/// Pose prediction for display latency (F16): extrapolate by
/// velocity, clamped so a tracking glitch cannot fling the view.
pub fn predict_pose(prev: &Pose, current: &Pose, ahead_ms: u64, max_speed_mps: f32) -> Pose {
    let mut v = prev.velocity_to(current);
    let speed = v.length();
    if speed > max_speed_mps && speed > 0.0 {
        v = v.scale(max_speed_mps / speed);
    }
    Pose {
        position: current.position.plus(v.scale(ahead_ms as f32 / 1000.0)),
        orientation: current.orientation,
        at_ms: current.at_ms + ahead_ms,
        tracked: current.tracked,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrSessionMode {
    Inline,
    ImmersiveVr,
    ImmersiveAr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceSpace {
    Viewer,
    Local,
    LocalFloor,
    BoundedFloor,
    Unbounded,
}

/// Capability report the host fills from `navigator.xr` probes.
/// This module only interprets it; it cannot probe a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct XrCapabilities {
    pub webxr_present: bool,
    pub immersive_vr: bool,
    pub immersive_ar: bool,
    pub local_floor: bool,
    pub bounded_floor: bool,
    pub hand_tracking: bool,
    pub layers: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XrDecision {
    pub mode: Option<XrSessionMode>,
    pub reference_space: ReferenceSpace,
    pub reasons: Vec<String>,
}

pub fn decide_xr_session(caps: &XrCapabilities, prefer_ar: bool) -> XrDecision {
    let mut reasons = Vec::new();
    if !caps.webxr_present {
        reasons.push("navigator.xr not present".into());
        return XrDecision {
            mode: None,
            reference_space: ReferenceSpace::Viewer,
            reasons,
        };
    }
    let mode = if prefer_ar && caps.immersive_ar {
        Some(XrSessionMode::ImmersiveAr)
    } else if caps.immersive_vr {
        Some(XrSessionMode::ImmersiveVr)
    } else if caps.immersive_ar {
        Some(XrSessionMode::ImmersiveAr)
    } else {
        reasons.push("no immersive mode supported; inline only".into());
        Some(XrSessionMode::Inline)
    };
    let reference_space = if caps.bounded_floor {
        ReferenceSpace::BoundedFloor
    } else if caps.local_floor {
        ReferenceSpace::LocalFloor
    } else {
        ReferenceSpace::Local
    };
    XrDecision {
        mode,
        reference_space,
        reasons,
    }
}

/// Per-eye projection parameters (F16): symmetric-frustum model
/// with IPD offset; real optics calibration is the device's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeParams {
    pub ipd_m: f32,
    pub fov_y_deg: f32,
    pub aspect: f32,
    pub near_m: f32,
    pub far_m: f32,
}

impl EyeParams {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(0.04..=0.09).contains(&self.ipd_m) {
            return Err("XR_IPD_RANGE");
        }
        if !(30.0..=170.0).contains(&self.fov_y_deg) {
            return Err("XR_FOV_RANGE");
        }
        if self.near_m <= 0.0 || self.far_m <= self.near_m {
            return Err("XR_DEPTH_RANGE");
        }
        if self.aspect <= 0.0 {
            return Err("XR_ASPECT_RANGE");
        }
        Ok(())
    }
    pub fn eye_offset(&self, left: bool) -> Vec3 {
        Vec3 {
            x: if left {
                -self.ipd_m / 2.0
            } else {
                self.ipd_m / 2.0
            },
            y: 0.0,
            z: 0.0,
        }
    }
    /// Vertical frustum half-extent at the near plane.
    pub fn frustum_half_height(&self) -> f32 {
        (self.fov_y_deg.to_radians() / 2.0).tan() * self.near_m
    }
}

/// Controller/hand input model (F16): buttons as bitmask,
/// axes with deadzone, squeeze/trigger as analog 0..=1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct XrInput {
    pub handedness: Handedness,
    pub buttons: u32,
    pub trigger: f32,
    pub squeeze: f32,
    pub thumbstick: (f32, f32),
    pub pose: Option<Pose>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handedness {
    Left,
    Right,
    None,
}

pub const BUTTON_TRIGGER: u32 = 1 << 0;
pub const BUTTON_SQUEEZE: u32 = 1 << 1;
pub const BUTTON_THUMBSTICK: u32 = 1 << 2;
pub const BUTTON_A_OR_X: u32 = 1 << 3;
pub const BUTTON_B_OR_Y: u32 = 1 << 4;

impl XrInput {
    pub fn pressed(&self, button: u32) -> bool {
        self.buttons & button != 0
    }
    pub fn stick_with_deadzone(&self, deadzone: f32) -> (f32, f32) {
        let (x, y) = self.thumbstick;
        let mag = (x * x + y * y).sqrt();
        if mag <= deadzone || mag == 0.0 {
            (0.0, 0.0)
        } else {
            let scaled = ((mag - deadzone) / (1.0 - deadzone)).min(1.0) / mag;
            (x * scaled, y * scaled)
        }
    }
    /// Select action = trigger pulled past threshold (edge
    /// detection is the caller's frame-to-frame comparison).
    pub fn selecting(&self) -> bool {
        self.trigger >= 0.9 || self.pressed(BUTTON_TRIGGER)
    }
}

/// Edge detector for buttons across frames.
pub fn button_edges(prev: u32, current: u32) -> (u32, u32) {
    (current & !prev, prev & !current) // (pressed, released)
}

/// Play-area bounds check (bounded-floor model): point inside
/// an axis-aligned rectangle, with a safety margin.
pub fn inside_bounds(point: Vec3, half_extents: (f32, f32), margin_m: f32) -> bool {
    point.x.abs() <= (half_extents.0 - margin_m).max(0.0)
        && point.z.abs() <= (half_extents.1 - margin_m).max(0.0)
}

// ---- Web workers (F09) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerTaskKind {
    Parse,
    Simulate,
    Render,
    Decode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerTask {
    pub id: u64,
    pub kind: WorkerTaskKind,
    pub priority: u8, // lower = sooner
    pub deadline_ms: Option<u64>,
    pub payload_bytes: u64,
}

/// Bounded worker task queue model: priority order, deadline
/// drops, backpressure when full (D12/D40). Execution is the
/// host's; this decides admission and order.
#[derive(Debug, Clone)]
pub struct WorkerQueue {
    pub capacity: usize,
    tasks: Vec<WorkerTask>,
    pub dropped_deadline: u64,
    pub rejected_full: u64,
}

impl WorkerQueue {
    pub fn new(capacity: usize) -> WorkerQueue {
        WorkerQueue {
            capacity: capacity.max(1),
            tasks: Vec::new(),
            dropped_deadline: 0,
            rejected_full: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.tasks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }
    pub fn submit(&mut self, task: WorkerTask) -> Result<(), &'static str> {
        if self.tasks.len() >= self.capacity {
            self.rejected_full += 1;
            return Err("WORKER_QUEUE_FULL");
        }
        self.tasks.push(task);
        Ok(())
    }
    /// Next task: expired-deadline tasks are dropped (counted),
    /// then lowest priority value, then earliest deadline, then id.
    pub fn next(&mut self, now_ms: u64) -> Option<WorkerTask> {
        let before = self.tasks.len();
        self.tasks
            .retain(|t| t.deadline_ms.map(|d| d >= now_ms).unwrap_or(true));
        self.dropped_deadline += (before - self.tasks.len()) as u64;
        if self.tasks.is_empty() {
            return None;
        }
        let mut best = 0usize;
        for i in 1..self.tasks.len() {
            let (a, b) = (&self.tasks[i], &self.tasks[best]);
            let key = |t: &WorkerTask| (t.priority, t.deadline_ms.unwrap_or(u64::MAX), t.id);
            if key(a) < key(b) {
                best = i;
            }
        }
        Some(self.tasks.remove(best))
    }
    pub fn cancel(&mut self, id: u64) -> bool {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() != before
    }
}

/// Transferable-buffer decision: transfer (zero-copy) only for
/// large payloads the sender no longer needs.
pub fn should_transfer(payload_bytes: u64, sender_needs_it: bool) -> bool {
    payload_bytes >= 65_536 && !sender_needs_it
}

// ---- Live streaming (F18) ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamBudget {
    pub target_latency_ms: u64,
    pub max_latency_ms: u64,
    pub bitrate_kbps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamHealth {
    Healthy,
    Degraded,
    OverBudget,
}

pub fn stream_health(
    budget: &StreamBudget,
    observed_latency_ms: u64,
    dropped_frames: u32,
    total_frames: u32,
) -> StreamHealth {
    if observed_latency_ms > budget.max_latency_ms {
        return StreamHealth::OverBudget;
    }
    let drop_rate = if total_frames == 0 {
        0.0
    } else {
        dropped_frames as f32 / total_frames as f32
    };
    if observed_latency_ms > budget.target_latency_ms || drop_rate > 0.02 {
        StreamHealth::Degraded
    } else {
        StreamHealth::Healthy
    }
}

/// Adaptive bitrate step for live preview: halve on over-budget,
/// grow 25% when healthy, always within [min, max] (F18/F10).
pub fn adapt_bitrate(current_kbps: u32, health: StreamHealth, min_kbps: u32, max_kbps: u32) -> u32 {
    let next = match health {
        StreamHealth::OverBudget => current_kbps / 2,
        StreamHealth::Degraded => current_kbps * 3 / 4,
        StreamHealth::Healthy => current_kbps + current_kbps / 4,
    };
    next.clamp(min_kbps.max(1), max_kbps.max(min_kbps.max(1)))
}

/// Authenticated stream access model (F18/D14): token expiry
/// and scope check; token issuance/verification crypto is the
/// server's job, this is the decision shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamAccess {
    pub expires_at_ms: u64,
    pub can_view: bool,
    pub can_comment: bool,
    pub revoked: bool,
}

pub fn stream_access_allowed(
    access: &StreamAccess,
    now_ms: u64,
    need_comment: bool,
) -> Result<(), &'static str> {
    if access.revoked {
        return Err("STREAM_REVOKED");
    }
    if now_ms >= access.expires_at_ms {
        return Err("STREAM_TOKEN_EXPIRED");
    }
    if !access.can_view {
        return Err("STREAM_VIEW_DENIED");
    }
    if need_comment && !access.can_comment {
        return Err("STREAM_COMMENT_DENIED");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(x: f32, at_ms: u64) -> Pose {
        Pose {
            position: Vec3 { x, y: 1.6, z: 0.0 },
            orientation: Quat::IDENTITY,
            at_ms,
            tracked: true,
        }
    }

    #[test]
    fn vec_and_quat_math() {
        assert_eq!(
            Vec3 {
                x: 3.0,
                y: 4.0,
                z: 0.0
            }
            .length(),
            5.0
        );
        assert_eq!(Vec3::ZERO.normalized(), Vec3::ZERO);
        // 90 degrees about Y: forward -Z rotates to -X.
        let q = Quat {
            x: 0.0,
            y: (0.5f32).sqrt(),
            z: 0.0,
            w: (0.5f32).sqrt(),
        };
        let f = q.rotate(Vec3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        });
        assert!((f.x + 1.0).abs() < 0.001 && f.z.abs() < 0.001);
        let mid = Quat::IDENTITY.slerp(q, 0.5);
        assert!((mid.dot(mid) - 1.0).abs() < 0.001);
    }

    #[test]
    fn pose_velocity_prediction_clamped() {
        let a = pose(0.0, 0);
        let b = pose(0.1, 100); // 1 m/s
        assert!((a.velocity_to(&b).x - 1.0).abs() < 0.001);
        let predicted = predict_pose(&a, &b, 50, 3.0);
        assert!((predicted.position.x - 0.15).abs() < 0.001);
        // Glitch: 100 m in 100 ms clamps to max speed.
        let glitch = predict_pose(&a, &pose(100.0, 100), 100, 3.0);
        assert!(glitch.position.x <= 100.3);
        assert_eq!(
            pose(0.0, 0).forward(),
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: -1.0
            }
        );
    }

    #[test]
    fn xr_decision_honest_without_device() {
        let none = decide_xr_session(&XrCapabilities::default(), false);
        assert_eq!(none.mode, None);
        let caps = XrCapabilities {
            webxr_present: true,
            immersive_vr: true,
            local_floor: true,
            ..Default::default()
        };
        let d = decide_xr_session(&caps, false);
        assert_eq!(d.mode, Some(XrSessionMode::ImmersiveVr));
        assert_eq!(d.reference_space, ReferenceSpace::LocalFloor);
        let inline = decide_xr_session(
            &XrCapabilities {
                webxr_present: true,
                ..Default::default()
            },
            true,
        );
        assert_eq!(inline.mode, Some(XrSessionMode::Inline));
    }

    #[test]
    fn eye_params_and_bounds() {
        let eye = EyeParams {
            ipd_m: 0.064,
            fov_y_deg: 90.0,
            aspect: 1.0,
            near_m: 0.1,
            far_m: 100.0,
        };
        assert!(eye.validate().is_ok());
        assert!((eye.frustum_half_height() - 0.1).abs() < 0.001);
        assert_eq!(eye.eye_offset(true).x, -0.032);
        assert!(EyeParams { ipd_m: 0.2, ..eye }.validate().is_err());
        assert!(inside_bounds(
            Vec3 {
                x: 0.5,
                y: 0.0,
                z: 0.5
            },
            (1.0, 1.0),
            0.2
        ));
        assert!(!inside_bounds(
            Vec3 {
                x: 0.9,
                y: 0.0,
                z: 0.0
            },
            (1.0, 1.0),
            0.2
        ));
    }

    #[test]
    fn xr_input_deadzone_edges_select() {
        let input = XrInput {
            handedness: Handedness::Right,
            buttons: BUTTON_A_OR_X,
            trigger: 0.95,
            squeeze: 0.0,
            thumbstick: (0.05, 0.0),
            pose: None,
        };
        assert!(input.pressed(BUTTON_A_OR_X));
        assert!(input.selecting());
        assert_eq!(input.stick_with_deadzone(0.1), (0.0, 0.0));
        let pushed = XrInput {
            thumbstick: (1.0, 0.0),
            ..input
        };
        let (x, _) = pushed.stick_with_deadzone(0.1);
        assert!((x - 1.0).abs() < 0.001);
        assert_eq!(button_edges(0b001, 0b110), (0b110, 0b001));
    }

    #[test]
    fn worker_queue_priority_deadline_backpressure() {
        let mut q = WorkerQueue::new(2);
        let task = |id, priority, deadline_ms| WorkerTask {
            id,
            kind: WorkerTaskKind::Parse,
            priority,
            deadline_ms,
            payload_bytes: 0,
        };
        q.submit(task(1, 5, None)).unwrap();
        q.submit(task(2, 1, Some(100))).unwrap();
        assert!(q.submit(task(3, 0, None)).is_err());
        assert_eq!(q.rejected_full, 1);
        // At t=200 task 2 is expired and dropped, task 1 runs.
        assert_eq!(q.next(200).unwrap().id, 1);
        assert_eq!(q.dropped_deadline, 1);
        assert!(q.next(200).is_none());
        q.submit(task(4, 1, None)).unwrap();
        assert!(q.cancel(4));
        assert!(should_transfer(1_000_000, false));
        assert!(!should_transfer(1_000_000, true));
        assert!(!should_transfer(10, false));
    }

    #[test]
    fn stream_health_bitrate_access() {
        let budget = StreamBudget {
            target_latency_ms: 500,
            max_latency_ms: 2000,
            bitrate_kbps: 4000,
        };
        assert_eq!(stream_health(&budget, 300, 0, 100), StreamHealth::Healthy);
        assert_eq!(stream_health(&budget, 900, 0, 100), StreamHealth::Degraded);
        assert_eq!(stream_health(&budget, 300, 10, 100), StreamHealth::Degraded);
        assert_eq!(
            stream_health(&budget, 3000, 0, 100),
            StreamHealth::OverBudget
        );
        assert_eq!(
            adapt_bitrate(4000, StreamHealth::OverBudget, 500, 8000),
            2000
        );
        assert_eq!(adapt_bitrate(7900, StreamHealth::Healthy, 500, 8000), 8000);
        let access = StreamAccess {
            expires_at_ms: 1000,
            can_view: true,
            can_comment: false,
            revoked: false,
        };
        assert!(stream_access_allowed(&access, 500, false).is_ok());
        assert_eq!(
            stream_access_allowed(&access, 500, true),
            Err("STREAM_COMMENT_DENIED")
        );
        assert_eq!(
            stream_access_allowed(&access, 1000, false),
            Err("STREAM_TOKEN_EXPIRED")
        );
    }
}
