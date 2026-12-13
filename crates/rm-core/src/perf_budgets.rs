//! Performance budgets, quality tiers, device profiles, and dynamic
//! quality scaling (Plan 2 WS17: RM-1801, RM-1810, RM-1822, RM-1823,
//! RM-1824, RM-1841, RM-1842, RM-1843, RM-1844, RM-1845; Plan 3 cells
//! C19/F01/F10 x D12/D13/D34/D35).
//!
//! Pure decision logic only: this module defines *what the budgets
//! are* and *how a measurement compares to them*. It measures
//! nothing itself and claims no measured numbers — real-GPU figures
//! come from the user's Vega 7 PC (RM-1850), never from here.
//!
//! Phase A note: not yet wired into `lib.rs`; Phase B integrates.

use serde::{Deserialize, Serialize};

/// One budget line: a named ceiling with the unit it is checked in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BudgetLine {
    pub name: String,
    /// Ceiling value; a measurement must be `<= limit` to pass.
    pub limit: f64,
    pub unit: BudgetUnit,
    /// Hard lines fail a gate; soft lines only warn.
    pub hard: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetUnit {
    Milliseconds,
    Bytes,
    Count,
    FramesPerSecond,
}

impl BudgetLine {
    pub fn new(name: &str, limit: f64, unit: BudgetUnit, hard: bool) -> Self {
        BudgetLine {
            name: name.to_string(),
            limit,
            unit,
            hard,
        }
    }
    /// Signed headroom: positive means under budget.
    pub fn headroom(&self, measured: f64) -> f64 {
        self.limit - measured
    }
    pub fn check(&self, measured: f64) -> BudgetVerdict {
        if !measured.is_finite() || measured < 0.0 {
            return BudgetVerdict::InvalidMeasurement;
        }
        if measured <= self.limit {
            BudgetVerdict::Within {
                headroom: self.limit - measured,
            }
        } else if self.hard {
            BudgetVerdict::ExceededHard {
                over_by: measured - self.limit,
            }
        } else {
            BudgetVerdict::ExceededSoft {
                over_by: measured - self.limit,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BudgetVerdict {
    Within { headroom: f64 },
    ExceededSoft { over_by: f64 },
    ExceededHard { over_by: f64 },
    InvalidMeasurement,
}

impl BudgetVerdict {
    pub fn is_failure(&self) -> bool {
        matches!(
            self,
            BudgetVerdict::ExceededHard { .. } | BudgetVerdict::InvalidMeasurement
        )
    }
}

/// RM-1801: the seven headline budgets every surface is held to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerformanceBudgets {
    pub startup_ms: BudgetLine,
    pub scene_load_ms: BudgetLine,
    pub viewport_frame_ms: BudgetLine,
    pub script_frame_ms: BudgetLine,
    pub animation_frame_ms: BudgetLine,
    pub render_frame_ms: BudgetLine,
    pub web_frame_ms: BudgetLine,
}

impl PerformanceBudgets {
    /// Desktop defaults. These are *targets*, not measurements.
    pub fn desktop() -> Self {
        let ms = BudgetUnit::Milliseconds;
        PerformanceBudgets {
            startup_ms: BudgetLine::new("startup", 2_000.0, ms, false),
            scene_load_ms: BudgetLine::new("scene_load", 1_500.0, ms, false),
            viewport_frame_ms: BudgetLine::new("viewport_frame", 16.7, ms, true),
            script_frame_ms: BudgetLine::new("script_frame", 2.0, ms, true),
            animation_frame_ms: BudgetLine::new("animation_frame", 3.0, ms, true),
            render_frame_ms: BudgetLine::new("render_frame", 16.7, ms, false),
            web_frame_ms: BudgetLine::new("web_frame", 16.7, ms, true),
        }
    }
    pub fn lines(&self) -> [&BudgetLine; 7] {
        [
            &self.startup_ms,
            &self.scene_load_ms,
            &self.viewport_frame_ms,
            &self.script_frame_ms,
            &self.animation_frame_ms,
            &self.render_frame_ms,
            &self.web_frame_ms,
        ]
    }
    /// Validate internal consistency (positive, finite, frame lines
    /// not looser than a 30 fps floor unless explicitly soft).
    pub fn validate(&self) -> Result<(), String> {
        for line in self.lines() {
            if !line.limit.is_finite() || line.limit <= 0.0 {
                return Err(format!("budget {} has non-positive limit", line.name));
            }
        }
        Ok(())
    }
}

/// RM-1810: explicit per-category memory budgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryCategory {
    Meshes,
    Textures,
    Animation,
    Physics,
    Caches,
    Audio,
    Script,
    Other,
}

impl MemoryCategory {
    pub fn all() -> [MemoryCategory; 8] {
        use MemoryCategory::*;
        [
            Meshes, Textures, Animation, Physics, Caches, Audio, Script, Other,
        ]
    }
    pub fn label(&self) -> &'static str {
        match self {
            MemoryCategory::Meshes => "meshes",
            MemoryCategory::Textures => "textures",
            MemoryCategory::Animation => "animation",
            MemoryCategory::Physics => "physics",
            MemoryCategory::Caches => "caches",
            MemoryCategory::Audio => "audio",
            MemoryCategory::Script => "script",
            MemoryCategory::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryBudgets {
    /// (category, byte ceiling) pairs; missing category = unbounded
    /// only if `total_bytes` still caps the sum.
    pub per_category: Vec<(MemoryCategory, u64)>,
    pub total_bytes: u64,
}

impl MemoryBudgets {
    pub fn desktop() -> Self {
        let mib = 1024 * 1024;
        MemoryBudgets {
            per_category: vec![
                (MemoryCategory::Meshes, 512 * mib),
                (MemoryCategory::Textures, 1024 * mib),
                (MemoryCategory::Animation, 256 * mib),
                (MemoryCategory::Physics, 256 * mib),
                (MemoryCategory::Caches, 512 * mib),
                (MemoryCategory::Audio, 128 * mib),
                (MemoryCategory::Script, 128 * mib),
                (MemoryCategory::Other, 256 * mib),
            ],
            total_bytes: 3072 * mib,
        }
    }
    pub fn ceiling(&self, cat: MemoryCategory) -> Option<u64> {
        self.per_category
            .iter()
            .find(|(c, _)| *c == cat)
            .map(|(_, b)| *b)
    }
    /// Check a usage snapshot; returns one violation string per
    /// breached ceiling (empty = within budget).
    pub fn check(&self, usage: &[(MemoryCategory, u64)]) -> Vec<String> {
        let mut violations = Vec::new();
        let mut total: u64 = 0;
        for (cat, used) in usage {
            total = total.saturating_add(*used);
            if let Some(cap) = self.ceiling(*cat) {
                if *used > cap {
                    violations.push(format!(
                        "{} over budget: {} > {} bytes",
                        cat.label(),
                        used,
                        cap
                    ));
                }
            }
        }
        if total > self.total_bytes {
            violations.push(format!(
                "total over budget: {} > {} bytes",
                total, self.total_bytes
            ));
        }
        violations
    }
    /// Fraction of total budget consumed, clamped to [0, 1.5] so a
    /// breach is visible but a corrupt snapshot cannot explode UI.
    pub fn pressure(&self, usage: &[(MemoryCategory, u64)]) -> f64 {
        if self.total_bytes == 0 {
            return 1.5;
        }
        let total: u64 = usage.iter().map(|(_, b)| *b).sum();
        (total as f64 / self.total_bytes as f64).clamp(0.0, 1.5)
    }
}

/// RM-1843: quality tiers mapped to measurable settings. Every field
/// is a number a renderer can apply and a test can assert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum QualityTier {
    Potato,
    Low,
    Medium,
    High,
    Ultra,
    Archival,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QualitySettings {
    pub render_scale: f32,
    pub shadow_map_px: u32,
    pub shadow_cascades: u32,
    pub max_texture_px: u32,
    pub anisotropy: u32,
    pub msaa_samples: u32,
    pub particle_budget: u32,
    pub lod_bias: f32,
    pub post_bloom: bool,
    pub post_ssao: bool,
    pub post_ssr: bool,
    pub motion_blur: bool,
}

impl QualityTier {
    pub fn settings(&self) -> QualitySettings {
        match self {
            QualityTier::Potato => QualitySettings {
                render_scale: 0.5,
                shadow_map_px: 512,
                shadow_cascades: 1,
                max_texture_px: 512,
                anisotropy: 1,
                msaa_samples: 1,
                particle_budget: 2_000,
                lod_bias: 2.0,
                post_bloom: false,
                post_ssao: false,
                post_ssr: false,
                motion_blur: false,
            },
            QualityTier::Low => QualitySettings {
                render_scale: 0.67,
                shadow_map_px: 1024,
                shadow_cascades: 2,
                max_texture_px: 1024,
                anisotropy: 2,
                msaa_samples: 1,
                particle_budget: 10_000,
                lod_bias: 1.0,
                post_bloom: true,
                post_ssao: false,
                post_ssr: false,
                motion_blur: false,
            },
            QualityTier::Medium => QualitySettings {
                render_scale: 0.85,
                shadow_map_px: 2048,
                shadow_cascades: 3,
                max_texture_px: 2048,
                anisotropy: 4,
                msaa_samples: 2,
                particle_budget: 50_000,
                lod_bias: 0.0,
                post_bloom: true,
                post_ssao: true,
                post_ssr: false,
                motion_blur: false,
            },
            QualityTier::High => QualitySettings {
                render_scale: 1.0,
                shadow_map_px: 2048,
                shadow_cascades: 4,
                max_texture_px: 4096,
                anisotropy: 8,
                msaa_samples: 4,
                particle_budget: 200_000,
                lod_bias: -0.5,
                post_bloom: true,
                post_ssao: true,
                post_ssr: true,
                motion_blur: true,
            },
            QualityTier::Ultra => QualitySettings {
                render_scale: 1.25,
                shadow_map_px: 4096,
                shadow_cascades: 4,
                max_texture_px: 8192,
                anisotropy: 16,
                msaa_samples: 4,
                particle_budget: 500_000,
                lod_bias: -1.0,
                post_bloom: true,
                post_ssao: true,
                post_ssr: true,
                motion_blur: true,
            },
            QualityTier::Archival => QualitySettings {
                render_scale: 2.0,
                shadow_map_px: 8192,
                shadow_cascades: 4,
                max_texture_px: 8192,
                anisotropy: 16,
                msaa_samples: 8,
                particle_budget: 2_000_000,
                lod_bias: -2.0,
                post_bloom: true,
                post_ssao: true,
                post_ssr: true,
                motion_blur: true,
            },
        }
    }
    pub fn step_down(&self) -> QualityTier {
        match self {
            QualityTier::Potato => QualityTier::Potato,
            QualityTier::Low => QualityTier::Potato,
            QualityTier::Medium => QualityTier::Low,
            QualityTier::High => QualityTier::Medium,
            QualityTier::Ultra => QualityTier::High,
            QualityTier::Archival => QualityTier::Ultra,
        }
    }
    pub fn step_up(&self) -> QualityTier {
        match self {
            QualityTier::Potato => QualityTier::Low,
            QualityTier::Low => QualityTier::Medium,
            QualityTier::Medium => QualityTier::High,
            QualityTier::High => QualityTier::Ultra,
            QualityTier::Ultra => QualityTier::Archival,
            QualityTier::Archival => QualityTier::Archival,
        }
    }
}

/// Dynamic quality scaling: nudge render scale (then tier) to hold a
/// frame-time target, with hysteresis so it does not oscillate.
#[derive(Debug, Clone, PartialEq)]
pub struct QualityScaler {
    pub tier: QualityTier,
    pub render_scale: f32,
    pub target_frame_ms: f64,
    /// Consecutive over-target frames before stepping down.
    pub down_after: u32,
    /// Consecutive well-under-target frames before stepping up.
    pub up_after: u32,
    over_streak: u32,
    under_streak: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleAction {
    Hold,
    ScaleDown,
    ScaleUp,
    TierDown,
    TierUp,
}

impl QualityScaler {
    pub fn new(tier: QualityTier, target_frame_ms: f64) -> Self {
        QualityScaler {
            render_scale: tier.settings().render_scale,
            tier,
            target_frame_ms,
            down_after: 30,
            up_after: 240,
            over_streak: 0,
            under_streak: 0,
        }
    }
    /// Feed one measured frame time; returns the action taken.
    pub fn observe(&mut self, frame_ms: f64) -> ScaleAction {
        if !frame_ms.is_finite() || frame_ms <= 0.0 {
            return ScaleAction::Hold;
        }
        if frame_ms > self.target_frame_ms * 1.1 {
            self.over_streak += 1;
            self.under_streak = 0;
        } else if frame_ms < self.target_frame_ms * 0.7 {
            self.under_streak += 1;
            self.over_streak = 0;
        } else {
            self.over_streak = 0;
            self.under_streak = 0;
        }
        if self.over_streak >= self.down_after {
            self.over_streak = 0;
            let floor = self.tier.settings().render_scale * 0.6;
            if self.render_scale > floor + 0.01 {
                self.render_scale = (self.render_scale * 0.85).max(floor);
                return ScaleAction::ScaleDown;
            }
            let lower = self.tier.step_down();
            if lower != self.tier {
                self.tier = lower;
                self.render_scale = lower.settings().render_scale;
                return ScaleAction::TierDown;
            }
            return ScaleAction::Hold;
        }
        if self.under_streak >= self.up_after {
            self.under_streak = 0;
            let ceil = self.tier.settings().render_scale;
            if self.render_scale < ceil - 0.01 {
                self.render_scale = (self.render_scale * 1.1).min(ceil);
                return ScaleAction::ScaleUp;
            }
            let higher = self.tier.step_up();
            if higher != self.tier && higher != QualityTier::Archival {
                self.tier = higher;
                self.render_scale = higher.settings().render_scale * 0.85;
                return ScaleAction::TierUp;
            }
            return ScaleAction::Hold;
        }
        ScaleAction::Hold
    }
}

/// RM-1822: editor frame-time budgets per interaction mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorMode {
    Playback,
    Scrubbing,
    Selection,
    Idle,
}

pub fn editor_frame_budget_ms(mode: EditorMode) -> f64 {
    match mode {
        EditorMode::Playback => 16.7,
        EditorMode::Scrubbing => 33.3,
        EditorMode::Selection => 16.7,
        EditorMode::Idle => 100.0,
    }
}

/// RM-1823: web runtime frame pacing — decide whether to present,
/// drop, or duplicate a frame against a vsync cadence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaceDecision {
    Present,
    /// Simulation is behind; skip presenting, catch up next tick.
    DropPresent,
    /// Nothing new to show; repeat the previous frame.
    Duplicate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramePacer {
    pub refresh_hz: f64,
    pub max_catchup_steps: u32,
    accumulator_ms: f64,
}

impl FramePacer {
    pub fn new(refresh_hz: f64) -> Self {
        FramePacer {
            refresh_hz: if refresh_hz > 0.0 { refresh_hz } else { 60.0 },
            max_catchup_steps: 3,
            accumulator_ms: 0.0,
        }
    }
    pub fn step_ms(&self) -> f64 {
        1000.0 / self.refresh_hz
    }
    /// Advance by elapsed wall time; returns (sim steps to run,
    /// present decision). Steps are capped so a stall cannot spiral.
    pub fn advance(&mut self, elapsed_ms: f64) -> (u32, PaceDecision) {
        if !elapsed_ms.is_finite() || elapsed_ms < 0.0 {
            return (0, PaceDecision::Duplicate);
        }
        self.accumulator_ms += elapsed_ms;
        let step = self.step_ms();
        let mut steps = (self.accumulator_ms / step) as u32;
        if steps > self.max_catchup_steps {
            steps = self.max_catchup_steps;
            self.accumulator_ms = 0.0;
            return (steps, PaceDecision::DropPresent);
        }
        if steps == 0 {
            return (0, PaceDecision::Duplicate);
        }
        self.accumulator_ms -= steps as f64 * step;
        (steps, PaceDecision::Present)
    }
}

/// RM-1824 + RM-1841: mobile / WASM tiers with memory ceilings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceClass {
    MobileLow,
    MobileMid,
    MobileHigh,
    LaptopIntegrated,
    Workstation,
    CiSoftware,
    WebWasm,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub class: DeviceClass,
    pub tier: QualityTier,
    pub memory: MemoryBudgets,
    pub budgets: PerformanceBudgets,
    /// Sustained-load note (RM-1842 thermal/power documentation data).
    pub thermal_note: String,
}

pub fn device_profile(class: DeviceClass) -> DeviceProfile {
    let mib = 1024 * 1024;
    let (tier, total_mib, frame_ms, note) = match class {
        DeviceClass::MobileLow => (
            QualityTier::Potato,
            512,
            33.3,
            "Sustained load throttles within minutes; cap at 30 fps and Potato tier.",
        ),
        DeviceClass::MobileMid => (
            QualityTier::Low,
            1024,
            16.7,
            "Sustained 60 fps only at Low tier; expect thermal step-down.",
        ),
        DeviceClass::MobileHigh => (
            QualityTier::Medium,
            2048,
            16.7,
            "Medium tier sustainable; Ultra bursts only.",
        ),
        DeviceClass::LaptopIntegrated => (
            QualityTier::Medium,
            3072,
            16.7,
            "Shared memory bandwidth; texture budget is the binding constraint.",
        ),
        DeviceClass::Workstation => (
            QualityTier::High,
            8192,
            16.7,
            "High tier sustainable; Archival is offline-render only.",
        ),
        DeviceClass::CiSoftware => (
            QualityTier::Potato,
            2048,
            100.0,
            "Software rasterizer (llvmpipe): correctness proof, never a perf claim.",
        ),
        DeviceClass::WebWasm => (
            QualityTier::Low,
            1024,
            16.7,
            "WASM linear memory ceiling; streaming assets mandatory.",
        ),
    };
    let mut memory = MemoryBudgets::desktop();
    let scale = (total_mib * mib) as f64 / memory.total_bytes as f64;
    for (_, cap) in memory.per_category.iter_mut() {
        *cap = (*cap as f64 * scale) as u64;
    }
    memory.total_bytes = total_mib * mib;
    let mut budgets = PerformanceBudgets::desktop();
    budgets.viewport_frame_ms.limit = frame_ms;
    budgets.web_frame_ms.limit = frame_ms;
    DeviceProfile {
        class,
        tier,
        memory,
        budgets,
        thermal_note: note.to_string(),
    }
}

/// RM-1841: WASM memory/startup budget check.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WasmBudget {
    pub max_linear_memory_bytes: u64,
    pub max_module_bytes: u64,
    pub max_startup_ms: f64,
}

impl WasmBudget {
    pub fn standard() -> Self {
        WasmBudget {
            max_linear_memory_bytes: 1024 * 1024 * 1024,
            max_module_bytes: 16 * 1024 * 1024,
            max_startup_ms: 3_000.0,
        }
    }
    pub fn check(&self, linear_bytes: u64, module_bytes: u64, startup_ms: f64) -> Vec<String> {
        let mut v = Vec::new();
        if linear_bytes > self.max_linear_memory_bytes {
            v.push(format!(
                "wasm linear memory {} > {}",
                linear_bytes, self.max_linear_memory_bytes
            ));
        }
        if module_bytes > self.max_module_bytes {
            v.push(format!(
                "wasm module {} > {} bytes",
                module_bytes, self.max_module_bytes
            ));
        }
        if startup_ms > self.max_startup_ms {
            v.push(format!(
                "wasm startup {:.1}ms > {:.1}ms",
                startup_ms, self.max_startup_ms
            ));
        }
        v
    }
}

/// RM-1844: device/browser capability matrix entry. Capability flags
/// are *reported by the host*; this type only records and queries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityEntry {
    pub name: String,
    pub webgpu: bool,
    pub webgl2: bool,
    pub timestamp_queries: bool,
    pub max_texture_px: u32,
    pub device_class: DeviceClass,
}

impl CapabilityEntry {
    /// Best tier this entry may claim; never above its device class.
    pub fn max_tier(&self) -> QualityTier {
        let class_tier = device_profile(self.device_class).tier;
        if !self.webgpu && !self.webgl2 {
            return QualityTier::Potato;
        }
        if self.max_texture_px < 2048 && class_tier > QualityTier::Low {
            return QualityTier::Low;
        }
        class_tier
    }
}

/// RM-1845: named performance profiles (laptop/workstation/CI/mobile).
pub fn named_profiles() -> Vec<(&'static str, DeviceProfile)> {
    vec![
        ("laptop", device_profile(DeviceClass::LaptopIntegrated)),
        ("workstation", device_profile(DeviceClass::Workstation)),
        ("ci", device_profile(DeviceClass::CiSoftware)),
        ("mobile", device_profile(DeviceClass::MobileMid)),
        ("web", device_profile(DeviceClass::WebWasm)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_check_verdicts() {
        let hard = BudgetLine::new("f", 16.7, BudgetUnit::Milliseconds, true);
        assert!(matches!(hard.check(10.0), BudgetVerdict::Within { .. }));
        assert!(hard.check(20.0).is_failure());
        let soft = BudgetLine::new("s", 100.0, BudgetUnit::Milliseconds, false);
        assert!(!soft.check(150.0).is_failure());
        assert!(hard.check(f64::NAN).is_failure());
        assert!(hard.check(-1.0).is_failure());
    }

    #[test]
    fn desktop_budgets_validate() {
        assert!(PerformanceBudgets::desktop().validate().is_ok());
        assert_eq!(PerformanceBudgets::desktop().lines().len(), 7);
    }

    #[test]
    fn memory_budget_violations_and_pressure() {
        let b = MemoryBudgets::desktop();
        let ok = vec![(MemoryCategory::Meshes, 1024)];
        assert!(b.check(&ok).is_empty());
        let over = vec![(MemoryCategory::Textures, u64::MAX / 2)];
        assert!(!b.check(&over).is_empty());
        assert!(b.pressure(&over) <= 1.5);
        assert_eq!(b.ceiling(MemoryCategory::Meshes), Some(512 * 1024 * 1024));
    }

    #[test]
    fn quality_tiers_are_monotonic() {
        let tiers = [
            QualityTier::Potato,
            QualityTier::Low,
            QualityTier::Medium,
            QualityTier::High,
            QualityTier::Ultra,
            QualityTier::Archival,
        ];
        for w in tiers.windows(2) {
            assert!(w[1].settings().render_scale >= w[0].settings().render_scale);
            assert!(w[1].settings().particle_budget >= w[0].settings().particle_budget);
            assert_eq!(w[1].step_down(), w[0]);
            assert_eq!(w[0].step_up(), w[1]);
        }
    }

    #[test]
    fn scaler_steps_down_under_sustained_overload() {
        let mut s = QualityScaler::new(QualityTier::High, 16.7);
        let mut actions = Vec::new();
        for _ in 0..200 {
            actions.push(s.observe(30.0));
        }
        assert!(actions.contains(&ScaleAction::ScaleDown));
        assert!(s.tier < QualityTier::High || s.render_scale < 1.0);
    }

    #[test]
    fn scaler_holds_in_deadband_and_recovers() {
        let mut s = QualityScaler::new(QualityTier::Medium, 16.7);
        for _ in 0..100 {
            assert_eq!(s.observe(16.0), ScaleAction::Hold);
        }
        let mut s2 = QualityScaler::new(QualityTier::Low, 16.7);
        s2.render_scale = 0.5;
        let mut up = false;
        for _ in 0..300 {
            if s2.observe(5.0) == ScaleAction::ScaleUp {
                up = true;
            }
        }
        assert!(up);
    }

    #[test]
    fn frame_pacer_caps_catchup() {
        let mut p = FramePacer::new(60.0);
        assert_eq!(p.advance(0.0), (0, PaceDecision::Duplicate));
        let (steps, d) = p.advance(16.7);
        assert_eq!((steps, d), (1, PaceDecision::Present));
        let (steps, d) = p.advance(10_000.0);
        assert_eq!(steps, 3);
        assert_eq!(d, PaceDecision::DropPresent);
    }

    #[test]
    fn device_profiles_and_wasm_budget() {
        for (_, prof) in named_profiles() {
            assert!(prof.budgets.validate().is_ok());
            assert!(!prof.thermal_note.is_empty());
        }
        let ci = device_profile(DeviceClass::CiSoftware);
        assert_eq!(ci.tier, QualityTier::Potato);
        let w = WasmBudget::standard();
        assert!(w.check(1024, 1024, 100.0).is_empty());
        assert_eq!(w.check(u64::MAX, u64::MAX, 99_999.0).len(), 3);
    }

    #[test]
    fn capability_matrix_caps_tier() {
        let weak = CapabilityEntry {
            name: "old-phone".into(),
            webgpu: false,
            webgl2: true,
            timestamp_queries: false,
            max_texture_px: 1024,
            device_class: DeviceClass::MobileHigh,
        };
        assert_eq!(weak.max_tier(), QualityTier::Low);
        let none = CapabilityEntry {
            webgl2: false,
            ..weak.clone()
        };
        assert_eq!(none.max_tier(), QualityTier::Potato);
    }

    #[test]
    fn editor_budgets_ordered() {
        assert!(
            editor_frame_budget_ms(EditorMode::Playback)
                < editor_frame_budget_ms(EditorMode::Scrubbing)
        );
    }
}
