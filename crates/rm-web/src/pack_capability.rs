//! Mega pack (Plan 3 domain F): capability tiers & budgets.
//!
//! Pure logic only: the caller probes the browser/device and
//! fills [`CapabilityProbe`]; this module decides tiers,
//! feature gates, and budgets. It claims nothing about real
//! WebGPU pixels or real devices — those need browser proof.
//! Covers F01 WASM core, F02 WebGPU, F03 WebGL2 fallback,
//! F10 mobile performance, F19 browser/device matrix model.

/// Rendering backend tier, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BackendTier {
    Unsupported = 0,
    Canvas2d = 1,
    WebGl2 = 2,
    WebGpu = 3,
}

impl BackendTier {
    pub fn name(self) -> &'static str {
        match self {
            BackendTier::Unsupported => "unsupported",
            BackendTier::Canvas2d => "canvas2d",
            BackendTier::WebGl2 => "webgl2",
            BackendTier::WebGpu => "webgpu",
        }
    }
    /// Features this tier can present (model, not a device claim).
    pub fn features(self) -> TierFeatures {
        match self {
            BackendTier::WebGpu => TierFeatures {
                compute_shaders: true,
                storage_buffers: true,
                timestamp_queries: true,
                instancing: true,
                max_texture_dim: 8192,
                max_draw_calls: 4096,
            },
            BackendTier::WebGl2 => TierFeatures {
                compute_shaders: false,
                storage_buffers: false,
                timestamp_queries: false,
                instancing: true,
                max_texture_dim: 4096,
                max_draw_calls: 1024,
            },
            BackendTier::Canvas2d => TierFeatures {
                compute_shaders: false,
                storage_buffers: false,
                timestamp_queries: false,
                instancing: false,
                max_texture_dim: 2048,
                max_draw_calls: 256,
            },
            BackendTier::Unsupported => TierFeatures {
                compute_shaders: false,
                storage_buffers: false,
                timestamp_queries: false,
                instancing: false,
                max_texture_dim: 0,
                max_draw_calls: 0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierFeatures {
    pub compute_shaders: bool,
    pub storage_buffers: bool,
    pub timestamp_queries: bool,
    pub instancing: bool,
    pub max_texture_dim: u32,
    pub max_draw_calls: u32,
}

/// What the host measured/probed. All fields caller-supplied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapabilityProbe {
    pub wasm: bool,
    pub wasm_simd: bool,
    pub wasm_threads: bool,
    pub webgpu_adapter: bool,
    pub webgl2_context: bool,
    pub canvas2d: bool,
    pub offscreen_canvas: bool,
    pub web_worker: bool,
    pub shared_array_buffer: bool,
    pub device_memory_gib: Option<f32>,
    pub hardware_concurrency: u32,
    pub max_texture_dim: u32,
    pub device_pixel_ratio: f32,
    pub touch: bool,
    pub coarse_pointer: bool,
}

impl Default for CapabilityProbe {
    fn default() -> Self {
        CapabilityProbe {
            wasm: false,
            wasm_simd: false,
            wasm_threads: false,
            webgpu_adapter: false,
            webgl2_context: false,
            canvas2d: false,
            offscreen_canvas: false,
            web_worker: false,
            shared_array_buffer: false,
            device_memory_gib: None,
            hardware_concurrency: 1,
            max_texture_dim: 0,
            device_pixel_ratio: 1.0,
            touch: false,
            coarse_pointer: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierDecision {
    pub tier: BackendTier,
    pub reasons: Vec<String>,
    /// Ordered fallbacks if the chosen tier fails at runtime.
    pub fallback_chain: Vec<BackendTier>,
}

/// Select the best usable tier. WASM is required for the core;
/// without it the runtime is Unsupported regardless of canvas.
pub fn select_tier(probe: &CapabilityProbe) -> TierDecision {
    let mut reasons = Vec::new();
    if !probe.wasm {
        reasons.push("wasm unavailable: evaluation core cannot run".into());
        return TierDecision {
            tier: BackendTier::Unsupported,
            reasons,
            fallback_chain: vec![],
        };
    }
    let mut chain = Vec::new();
    if probe.webgpu_adapter {
        chain.push(BackendTier::WebGpu);
    } else {
        reasons.push("no WebGPU adapter reported".into());
    }
    if probe.webgl2_context {
        chain.push(BackendTier::WebGl2);
    } else {
        reasons.push("no WebGL2 context reported".into());
    }
    if probe.canvas2d {
        chain.push(BackendTier::Canvas2d);
    }
    if chain.is_empty() {
        reasons.push("no presentation surface reported".into());
        return TierDecision {
            tier: BackendTier::Unsupported,
            reasons,
            fallback_chain: vec![],
        };
    }
    let tier = chain[0];
    reasons.push(format!("selected {}", tier.name()));
    TierDecision {
        tier,
        reasons,
        fallback_chain: chain[1..].to_vec(),
    }
}

/// Runtime failure -> next tier, if any (never upgrades).
pub fn downgrade(current: BackendTier, chain: &[BackendTier]) -> Option<BackendTier> {
    chain.iter().copied().find(|t| *t < current)
}

/// Quality tier independent of backend (F10/D35).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum QualityTier {
    Low = 0,
    Medium = 1,
    High = 2,
    Ultra = 3,
}

impl QualityTier {
    pub fn name(self) -> &'static str {
        match self {
            QualityTier::Low => "low",
            QualityTier::Medium => "medium",
            QualityTier::High => "high",
            QualityTier::Ultra => "ultra",
        }
    }
    pub fn step_down(self) -> QualityTier {
        match self {
            QualityTier::Ultra => QualityTier::High,
            QualityTier::High => QualityTier::Medium,
            _ => QualityTier::Low,
        }
    }
    pub fn step_up(self) -> QualityTier {
        match self {
            QualityTier::Low => QualityTier::Medium,
            QualityTier::Medium => QualityTier::High,
            _ => QualityTier::Ultra,
        }
    }
    /// Render-scale multiplier and shadow/texture caps per tier.
    pub fn budget(self) -> QualityBudget {
        match self {
            QualityTier::Low => QualityBudget {
                render_scale: 0.5,
                max_texture_dim: 1024,
                shadow_map_dim: 512,
                particle_cap: 2_000,
                msaa_samples: 1,
            },
            QualityTier::Medium => QualityBudget {
                render_scale: 0.75,
                max_texture_dim: 2048,
                shadow_map_dim: 1024,
                particle_cap: 10_000,
                msaa_samples: 2,
            },
            QualityTier::High => QualityBudget {
                render_scale: 1.0,
                max_texture_dim: 4096,
                shadow_map_dim: 2048,
                particle_cap: 50_000,
                msaa_samples: 4,
            },
            QualityTier::Ultra => QualityBudget {
                render_scale: 1.0,
                max_texture_dim: 8192,
                shadow_map_dim: 4096,
                particle_cap: 200_000,
                msaa_samples: 4,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualityBudget {
    pub render_scale: f32,
    pub max_texture_dim: u32,
    pub shadow_map_dim: u32,
    pub particle_cap: u32,
    pub msaa_samples: u32,
}

/// Initial quality from probe: conservative on low memory /
/// coarse-pointer (mobile-class) devices (F10).
pub fn initial_quality(probe: &CapabilityProbe, tier: BackendTier) -> QualityTier {
    if tier == BackendTier::Unsupported || tier == BackendTier::Canvas2d {
        return QualityTier::Low;
    }
    let mem = probe.device_memory_gib.unwrap_or(4.0);
    if mem <= 2.0 || probe.hardware_concurrency <= 2 {
        return QualityTier::Low;
    }
    if probe.coarse_pointer && mem <= 4.0 {
        return QualityTier::Medium;
    }
    if tier == BackendTier::WebGpu && mem >= 8.0 && probe.hardware_concurrency >= 8 {
        return QualityTier::Ultra;
    }
    QualityTier::High
}

/// WASM linear-memory budget (F01/D13): pages of 64 KiB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasmMemoryBudget {
    pub initial_pages: u32,
    pub max_pages: u32,
}

impl WasmMemoryBudget {
    pub const PAGE_BYTES: u64 = 65_536;
    pub fn for_quality(q: QualityTier) -> WasmMemoryBudget {
        match q {
            QualityTier::Low => WasmMemoryBudget {
                initial_pages: 256,
                max_pages: 2_048,
            },
            QualityTier::Medium => WasmMemoryBudget {
                initial_pages: 512,
                max_pages: 4_096,
            },
            QualityTier::High => WasmMemoryBudget {
                initial_pages: 1_024,
                max_pages: 8_192,
            },
            QualityTier::Ultra => WasmMemoryBudget {
                initial_pages: 2_048,
                max_pages: 16_384,
            },
        }
    }
    pub fn max_bytes(&self) -> u64 {
        self.max_pages as u64 * Self::PAGE_BYTES
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.initial_pages == 0 || self.initial_pages > self.max_pages {
            return Err("initial pages must be in 1..=max_pages".into());
        }
        // wasm32 hard ceiling: 65536 pages = 4 GiB.
        if self.max_pages > 65_536 {
            return Err("max_pages exceeds wasm32 4 GiB ceiling".into());
        }
        Ok(())
    }
    /// True when `used_bytes` crosses `warn_fraction` of max.
    pub fn pressure(&self, used_bytes: u64, warn_fraction: f32) -> bool {
        let max = self.max_bytes();
        max > 0 && (used_bytes as f64) >= (max as f64) * (warn_fraction as f64)
    }
}

/// Effective drawing-buffer size: CSS size * DPR * render scale,
/// clamped to texture limits; never zero, never above cap.
pub fn drawing_buffer(
    css_w: u32,
    css_h: u32,
    dpr: f32,
    quality: QualityTier,
    tier: BackendTier,
) -> (u32, u32) {
    let scale = (dpr.max(0.25).min(4.0)) * quality.budget().render_scale;
    let cap = tier
        .features()
        .max_texture_dim
        .min(quality.budget().max_texture_dim)
        .max(1);
    let w = ((css_w as f32 * scale).round() as u32).clamp(1, cap);
    let h = ((css_h as f32 * scale).round() as u32).clamp(1, cap);
    (w, h)
}

/// Worker offload eligibility (F09): needs worker + offscreen
/// canvas for rendering; parsing/simulation need only a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerPlan {
    pub parse_off_thread: bool,
    pub simulate_off_thread: bool,
    pub render_off_thread: bool,
    pub threaded_wasm: bool,
}

pub fn worker_plan(probe: &CapabilityProbe) -> WorkerPlan {
    WorkerPlan {
        parse_off_thread: probe.web_worker,
        simulate_off_thread: probe.web_worker,
        render_off_thread: probe.web_worker && probe.offscreen_canvas,
        threaded_wasm: probe.wasm_threads && probe.shared_array_buffer,
    }
}

/// One row of the browser/device test matrix (F19). Status is
/// what a human/CI recorded; this module never invents a pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixStatus {
    Untested,
    Pass,
    Fail,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixCell {
    pub browser: String,
    pub os: String,
    pub tier: BackendTier,
    pub status: MatrixStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatrixSummary {
    pub total: usize,
    pub pass: usize,
    pub fail: usize,
    pub blocked: usize,
    pub untested: usize,
    /// pass / (pass+fail); None when nothing was executed.
    pub pass_rate: Option<f32>,
}

pub fn summarize_matrix(cells: &[MatrixCell]) -> MatrixSummary {
    let count = |s: MatrixStatus| cells.iter().filter(|c| c.status == s).count();
    let pass = count(MatrixStatus::Pass);
    let fail = count(MatrixStatus::Fail);
    MatrixSummary {
        total: cells.len(),
        pass,
        fail,
        blocked: count(MatrixStatus::Blocked),
        untested: count(MatrixStatus::Untested),
        pass_rate: if pass + fail > 0 {
            Some(pass as f32 / (pass + fail) as f32)
        } else {
            None
        },
    }
}

/// Missing (browser,tier) combinations from the required set.
pub fn matrix_gaps(
    cells: &[MatrixCell],
    required_browsers: &[&str],
    required_tiers: &[BackendTier],
) -> Vec<(String, BackendTier)> {
    let mut gaps = Vec::new();
    for b in required_browsers {
        for t in required_tiers {
            let present = cells
                .iter()
                .any(|c| c.browser == *b && c.tier == *t && c.status != MatrixStatus::Untested);
            if !present {
                gaps.push((b.to_string(), *t));
            }
        }
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe() -> CapabilityProbe {
        CapabilityProbe {
            wasm: true,
            canvas2d: true,
            hardware_concurrency: 8,
            device_memory_gib: Some(8.0),
            ..Default::default()
        }
    }

    #[test]
    fn tier_prefers_webgpu_then_webgl2_then_canvas() {
        let mut p = probe();
        p.webgpu_adapter = true;
        p.webgl2_context = true;
        let d = select_tier(&p);
        assert_eq!(d.tier, BackendTier::WebGpu);
        assert_eq!(
            d.fallback_chain,
            vec![BackendTier::WebGl2, BackendTier::Canvas2d]
        );
        p.webgpu_adapter = false;
        assert_eq!(select_tier(&p).tier, BackendTier::WebGl2);
        p.webgl2_context = false;
        assert_eq!(select_tier(&p).tier, BackendTier::Canvas2d);
    }

    #[test]
    fn no_wasm_is_unsupported_with_reason() {
        let mut p = probe();
        p.wasm = false;
        p.webgpu_adapter = true;
        let d = select_tier(&p);
        assert_eq!(d.tier, BackendTier::Unsupported);
        assert!(d.reasons[0].contains("wasm"));
    }

    #[test]
    fn downgrade_never_upgrades() {
        let chain = vec![BackendTier::WebGl2, BackendTier::Canvas2d];
        assert_eq!(
            downgrade(BackendTier::WebGpu, &chain),
            Some(BackendTier::WebGl2)
        );
        assert_eq!(downgrade(BackendTier::Canvas2d, &chain), None);
    }

    #[test]
    fn initial_quality_mobile_and_desktop() {
        let mut p = probe();
        assert_eq!(initial_quality(&p, BackendTier::WebGpu), QualityTier::Ultra);
        p.coarse_pointer = true;
        p.device_memory_gib = Some(4.0);
        assert_eq!(
            initial_quality(&p, BackendTier::WebGl2),
            QualityTier::Medium
        );
        p.device_memory_gib = Some(1.0);
        assert_eq!(initial_quality(&p, BackendTier::WebGl2), QualityTier::Low);
        assert_eq!(initial_quality(&p, BackendTier::Canvas2d), QualityTier::Low);
    }

    #[test]
    fn wasm_budget_bounds_and_pressure() {
        let b = WasmMemoryBudget::for_quality(QualityTier::Low);
        assert!(b.validate().is_ok());
        assert_eq!(b.max_bytes(), 2_048 * 65_536);
        assert!(b.pressure(b.max_bytes(), 0.9));
        assert!(!b.pressure(1024, 0.9));
        let bad = WasmMemoryBudget {
            initial_pages: 10,
            max_pages: 70_000,
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn drawing_buffer_clamps() {
        assert_eq!(
            drawing_buffer(1920, 1080, 2.0, QualityTier::High, BackendTier::WebGpu),
            (3840, 2160)
        );
        let (w, h) = drawing_buffer(
            100_000,
            100_000,
            4.0,
            QualityTier::Low,
            BackendTier::Canvas2d,
        );
        assert!(w <= 1024 && h <= 1024 && w >= 1);
        assert_eq!(
            drawing_buffer(0, 0, 1.0, QualityTier::High, BackendTier::WebGl2),
            (1, 1)
        );
    }

    #[test]
    fn worker_plan_gates() {
        let mut p = probe();
        assert!(!worker_plan(&p).render_off_thread);
        p.web_worker = true;
        assert!(worker_plan(&p).parse_off_thread);
        assert!(!worker_plan(&p).render_off_thread);
        p.offscreen_canvas = true;
        assert!(worker_plan(&p).render_off_thread);
        assert!(!worker_plan(&p).threaded_wasm);
        p.wasm_threads = true;
        p.shared_array_buffer = true;
        assert!(worker_plan(&p).threaded_wasm);
    }

    #[test]
    fn matrix_summary_and_gaps_honest() {
        let cells = vec![
            MatrixCell {
                browser: "chrome".into(),
                os: "linux".into(),
                tier: BackendTier::WebGl2,
                status: MatrixStatus::Pass,
            },
            MatrixCell {
                browser: "chrome".into(),
                os: "linux".into(),
                tier: BackendTier::WebGpu,
                status: MatrixStatus::Untested,
            },
        ];
        let s = summarize_matrix(&cells);
        assert_eq!((s.total, s.pass, s.untested), (2, 1, 1));
        assert_eq!(s.pass_rate, Some(1.0));
        assert_eq!(summarize_matrix(&[]).pass_rate, None);
        let gaps = matrix_gaps(&cells, &["chrome", "firefox"], &[BackendTier::WebGpu]);
        assert_eq!(gaps.len(), 2);
    }

    #[test]
    fn quality_steps_saturate() {
        assert_eq!(QualityTier::Low.step_down(), QualityTier::Low);
        assert_eq!(QualityTier::Ultra.step_up(), QualityTier::Ultra);
        assert_eq!(QualityTier::High.step_down(), QualityTier::Medium);
    }
}
