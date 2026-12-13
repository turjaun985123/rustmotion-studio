//! Phase D: GPU-plan consumer + render-pack adoption
//! (C10/C11/C14/C19 execution leg, RM-1804/RM-1807/RM-1829/
//! RM-1830).
//!
//! Phase C shipped `exec_gpu_plan` (barriers, transient
//! aliasing, budget verdicts, timestamp slots, staging ring)
//! as a pure planner. This consumer is the adapter the wgpu
//! renderer calls: it converts the live `rm_core` render
//! graph (passes + resources, the same shape
//! `graph_for_project` produces) into planner declarations,
//! runs the plan, and returns a [`SubmissionPlan`] — ordered
//! passes with the barriers to issue before each, transient
//! slot assignments to allocate, timestamp slots to write,
//! and named downgrade actions when device caps are exceeded.
//! It issues no wgpu calls itself: the renderer owns the
//! device, this module owns the decisions, so every decision
//! is unit-testable on llvmpipe CI without a GPU. No
//! performance number is claimed; byte counts are allocation
//! arithmetic from declared formats, labelled estimates.

use crate::exec_gpu_plan::{
    budget_verdict, plan_gpu_consumption, plan_timestamps, Barrier, DeviceCaps, GpuPlan, PassDecl,
    PlanError, ResourceDecl, SlotAssignment, TimestampPlan,
};
use rm_core::render_graph::{GraphDiagnostics, PassKind, RenderGraph};

/// Bytes per pixel for the formats the graph declares.
/// Unknown formats return `None` — the consumer refuses to
/// guess an allocation size.
pub fn format_bytes_per_pixel(format: &str) -> Option<u64> {
    match format {
        "Rgba8Unorm" | "Rgba8UnormSrgb" | "Bgra8Unorm" | "Bgra8UnormSrgb" | "Depth32Float" => {
            Some(4)
        }
        "Rgba16Float" => Some(8),
        "Rgba32Float" => Some(16),
        "R8Unorm" => Some(1),
        "Rg8Unorm" => Some(2),
        _ => None,
    }
}

/// Declared allocation size of one graph resource:
/// width * height * bpp * samples, saturating.
pub fn resource_bytes(format: &str, width: u32, height: u32, samples: u32) -> Option<u64> {
    let bpp = format_bytes_per_pixel(format)?;
    Some(
        u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(bpp)
            .saturating_mul(u64::from(samples.max(1))),
    )
}

/// Convert the live graph into planner declarations. Draw
/// calls per pass come from diagnostics when present (the
/// measured encode), else 0 — never invented. Imported =
/// non-transient (swapchain/history/readback arrive with
/// contents or persist across frames).
pub fn graph_declarations(
    graph: &RenderGraph,
    diagnostics: Option<&GraphDiagnostics>,
) -> Result<(Vec<PassDecl>, Vec<ResourceDecl>), PlanError> {
    let mut resources = Vec::with_capacity(graph.resources.len());
    for resource in &graph.resources {
        let bytes = resource_bytes(
            &resource.format,
            resource.width,
            resource.height,
            resource.samples,
        )
        .ok_or_else(|| {
            PlanError::Invalid(format!(
                "resource {} has unknown format {}",
                resource.name, resource.format
            ))
        })?;
        resources.push(ResourceDecl {
            name: resource.name.clone(),
            bytes,
            imported: !resource.transient,
        });
    }
    let passes = graph
        .passes
        .iter()
        .map(|pass| {
            let draw_calls = diagnostics
                .and_then(|diag| diag.timings.iter().find(|timing| timing.pass == pass.name))
                .map(|timing| timing.draw_calls)
                .unwrap_or(0);
            PassDecl {
                name: pass.name.clone(),
                reads: pass.inputs.clone(),
                writes: pass.outputs.clone(),
                draw_calls,
            }
        })
        .collect();
    Ok((passes, resources))
}

/// Downgrade actions the renderer applies instead of failing
/// the frame, decoded from `budget_verdict`'s named strings
/// into typed decisions. Unknown strings stay `Other` so a
/// new planner downgrade is visible, not dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DowngradeAction {
    ReduceTransientResolutionScale,
    MergeInstancedBatches,
    DisableOptionalPostPasses,
    Other(String),
}

pub fn decode_downgrade(text: &str) -> DowngradeAction {
    match text {
        "reduce transient resolution scale" => DowngradeAction::ReduceTransientResolutionScale,
        "merge instanced batches" => DowngradeAction::MergeInstancedBatches,
        "disable optional post passes" => DowngradeAction::DisableOptionalPostPasses,
        other => DowngradeAction::Other(other.to_string()),
    }
}

/// One pass as the renderer should submit it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmissionPass {
    pub name: String,
    pub kind: PassKind,
    pub draw_calls: u32,
    /// Barriers to issue before this pass (planner-inferred).
    pub barriers_before: Vec<Barrier>,
    /// Timestamp query slots (begin, end), `None` when the
    /// device lacks timestamp queries or the cap ran out —
    /// that pass is then honestly unmeasured.
    pub timestamp_slots: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubmissionPlan {
    pub passes: Vec<SubmissionPass>,
    pub slots: Vec<SlotAssignment>,
    pub transient_bytes: u64,
    pub unaliased_bytes: u64,
    pub total_draw_calls: u64,
    pub within_budget: bool,
    pub violations: Vec<String>,
    pub downgrades: Vec<DowngradeAction>,
    pub timestamps: TimestampPlan,
    /// Passes whose declared draw calls exceed their graph
    /// `max_draw_calls` bound (RM-1206): a typed refusal
    /// list, checked before any submission.
    pub draw_bound_violations: Vec<String>,
}

impl SubmissionPlan {
    /// Allocation saving from transient aliasing, bytes.
    pub fn aliasing_saving_bytes(&self) -> u64 {
        self.unaliased_bytes.saturating_sub(self.transient_bytes)
    }

    pub fn report_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "submission passes={} draws={} transient_bytes={} unaliased_bytes={} \
             within_budget={} timestamps_supported={} measured_passes={}",
            self.passes.len(),
            self.total_draw_calls,
            self.transient_bytes,
            self.unaliased_bytes,
            self.within_budget,
            self.timestamps.supported,
            self.timestamps.measured_passes.len()
        )];
        for pass in &self.passes {
            lines.push(format!(
                "pass {} kind={} draws={} barriers={} timestamps={:?}",
                pass.name,
                pass.kind.as_str(),
                pass.draw_calls,
                pass.barriers_before.len(),
                pass.timestamp_slots
            ));
        }
        for violation in &self.violations {
            lines.push(format!("violation {violation}"));
        }
        for violation in &self.draw_bound_violations {
            lines.push(format!("draw_bound {violation}"));
        }
        lines
    }
}

/// The consumer entry point: live graph + diagnostics +
/// device caps in, submission plan out. Planner errors
/// (read-before-write, unknown resource) propagate typed.
pub fn consume_graph(
    graph: &RenderGraph,
    diagnostics: Option<&GraphDiagnostics>,
    caps: &DeviceCaps,
) -> Result<SubmissionPlan, PlanError> {
    let (passes, resources) = graph_declarations(graph, diagnostics)?;
    let plan: GpuPlan = plan_gpu_consumption(&passes, &resources)?;
    let verdict = budget_verdict(&plan, caps);
    let timestamps = plan_timestamps(&plan.pass_order, caps);
    let mut draw_bound_violations = Vec::new();
    for (decl, graph_pass) in passes.iter().zip(graph.passes.iter()) {
        if decl.draw_calls > graph_pass.max_draw_calls {
            draw_bound_violations.push(format!(
                "{} draws {} over bound {}",
                decl.name, decl.draw_calls, graph_pass.max_draw_calls
            ));
        }
    }
    let submission_passes = graph
        .passes
        .iter()
        .enumerate()
        .map(|(index, graph_pass)| {
            let measured_index = timestamps
                .measured_passes
                .iter()
                .position(|name| name == &graph_pass.name);
            SubmissionPass {
                name: graph_pass.name.clone(),
                kind: graph_pass.kind,
                draw_calls: passes[index].draw_calls,
                barriers_before: plan
                    .barriers
                    .iter()
                    .filter(|barrier| barrier.before_pass == index)
                    .cloned()
                    .collect(),
                timestamp_slots: measured_index.map(|slot| (slot * 2, slot * 2 + 1)),
            }
        })
        .collect();
    Ok(SubmissionPlan {
        passes: submission_passes,
        slots: plan.slots,
        transient_bytes: plan.transient_bytes,
        unaliased_bytes: plan.unaliased_bytes,
        total_draw_calls: plan.total_draw_calls,
        within_budget: verdict.within_budget,
        violations: verdict.violations,
        downgrades: verdict
            .downgrades
            .iter()
            .map(|text| decode_downgrade(text))
            .collect(),
        timestamps,
        draw_bound_violations,
    })
}

/// Device caps from adapter identity + caller limits.
/// Software adapters (llvmpipe/lavapipe/SwiftShader/Cpu) get
/// timestamp queries reported unsupported unless the caller
/// explicitly measured support: llvmpipe timings must never
/// be presented as GPU pass timings.
pub fn caps_for_adapter(
    adapter_name: &str,
    device_type: &str,
    max_transient_bytes: u64,
    max_draw_calls: u64,
    max_passes: usize,
    caller_measured_timestamp_support: bool,
    max_timestamp_slots: usize,
) -> DeviceCaps {
    let haystack = format!(
        "{} {}",
        adapter_name.to_ascii_lowercase(),
        device_type.to_ascii_lowercase()
    );
    let software = ["llvmpipe", "lavapipe", "swiftshader", "cpu"]
        .iter()
        .any(|marker| haystack.contains(marker));
    DeviceCaps {
        max_transient_bytes,
        max_draw_calls,
        max_passes,
        timestamp_queries: caller_measured_timestamp_support && !software,
        max_timestamp_slots,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_core::render_graph::{PassTiming, RenderPass};

    fn graph() -> RenderGraph {
        let mut graph = RenderGraph::new();
        graph.add_resource("scene", "Rgba8UnormSrgb", 640, 360, 1, false);
        graph.add_resource("hdr", "Rgba16Float", 640, 360, 1, true);
        graph.add_resource("bloom_tex", "Rgba16Float", 320, 180, 1, true);
        graph.add_resource("swapchain", "Rgba8UnormSrgb", 640, 360, 1, false);
        let pass = |name: &str, kind: PassKind, inputs: &[&str], outputs: &[&str]| RenderPass {
            name: name.to_string(),
            kind,
            inputs: inputs.iter().map(|s| s.to_string()).collect(),
            outputs: outputs.iter().map(|s| s.to_string()).collect(),
            depends_on: Vec::new(),
            max_draw_calls: 1000,
        };
        graph.add_pass(pass("main", PassKind::Opaque, &["scene"], &["hdr"]));
        graph.add_pass(pass("bloom", PassKind::Post, &["hdr"], &["bloom_tex"]));
        graph.add_pass(pass(
            "composite",
            PassKind::Composite,
            &["hdr", "bloom_tex"],
            &["swapchain"],
        ));
        graph
    }

    fn caps() -> DeviceCaps {
        DeviceCaps {
            max_transient_bytes: u64::MAX,
            max_draw_calls: u64::MAX,
            max_passes: 64,
            timestamp_queries: true,
            max_timestamp_slots: 4,
        }
    }

    fn diagnostics() -> GraphDiagnostics {
        GraphDiagnostics {
            timings: vec![
                PassTiming {
                    pass: "main".to_string(),
                    kind: PassKind::Opaque,
                    draw_calls: 120,
                    encode_ms: 1.0,
                },
                PassTiming {
                    pass: "bloom".to_string(),
                    kind: PassKind::Post,
                    draw_calls: 6,
                    encode_ms: 0.2,
                },
                PassTiming {
                    pass: "composite".to_string(),
                    kind: PassKind::Composite,
                    draw_calls: 1,
                    encode_ms: 0.1,
                },
            ],
            total_draw_calls: 127,
            ..GraphDiagnostics::default()
        }
    }

    #[test]
    fn format_bytes_and_unknown_refusal() {
        assert_eq!(
            resource_bytes("Rgba16Float", 640, 360, 1),
            Some(640 * 360 * 8)
        );
        assert_eq!(resource_bytes("Depth32Float", 10, 10, 4), Some(1600));
        assert_eq!(resource_bytes("Bc7RgbaUnorm", 10, 10, 1), None);
    }

    #[test]
    fn consume_graph_plans_barriers_slots_timestamps() {
        let plan = consume_graph(&graph(), Some(&diagnostics()), &caps()).unwrap();
        assert_eq!(plan.passes.len(), 3);
        assert_eq!(plan.total_draw_calls, 127);
        assert!(plan.within_budget);
        // hdr (uses 0..2) and bloom_tex (1..2) overlap: no alias.
        assert_eq!(plan.aliasing_saving_bytes(), 0);
        assert_eq!(plan.transient_bytes, 640 * 360 * 8 + 320 * 180 * 8);
        // Timestamp cap 4 slots = 2 measured passes.
        assert_eq!(plan.passes[0].timestamp_slots, Some((0, 1)));
        assert_eq!(plan.passes[1].timestamp_slots, Some((2, 3)));
        assert_eq!(plan.passes[2].timestamp_slots, None);
        assert_eq!(
            plan.timestamps.unmeasured_passes,
            vec!["composite".to_string()]
        );
        // bloom reads hdr after main wrote it: RAW barrier.
        assert_eq!(plan.passes[1].barriers_before.len(), 1);
        assert!(plan.report_lines()[0].contains("measured_passes=2"));
    }

    #[test]
    fn over_budget_decodes_typed_downgrades() {
        let tight = DeviceCaps {
            max_transient_bytes: 1024,
            max_draw_calls: 10,
            max_passes: 2,
            ..caps()
        };
        let plan = consume_graph(&graph(), Some(&diagnostics()), &tight).unwrap();
        assert!(!plan.within_budget);
        assert_eq!(plan.violations.len(), 3);
        assert!(plan
            .downgrades
            .contains(&DowngradeAction::ReduceTransientResolutionScale));
        assert!(plan
            .downgrades
            .contains(&DowngradeAction::MergeInstancedBatches));
        assert!(plan
            .downgrades
            .contains(&DowngradeAction::DisableOptionalPostPasses));
        assert_eq!(
            decode_downgrade("something new"),
            DowngradeAction::Other("something new".to_string())
        );
    }

    #[test]
    fn draw_bound_violation_is_named() {
        let mut graph = graph();
        graph.passes[0].max_draw_calls = 10;
        let plan = consume_graph(&graph, Some(&diagnostics()), &caps()).unwrap();
        assert_eq!(plan.draw_bound_violations.len(), 1);
        assert!(plan.draw_bound_violations[0].contains("main"));
    }

    #[test]
    fn unknown_format_and_read_before_write_refused() {
        let mut bad = graph();
        bad.resources[1].format = "MysteryFormat".to_string();
        assert!(consume_graph(&bad, None, &caps()).is_err());
        let mut graph = RenderGraph::new();
        graph.add_resource("hdr", "Rgba16Float", 8, 8, 1, true);
        graph.add_resource("out", "Rgba8UnormSrgb", 8, 8, 1, false);
        graph.add_pass(RenderPass {
            name: "main".to_string(),
            kind: PassKind::Opaque,
            inputs: vec!["hdr".to_string()],
            outputs: vec!["out".to_string()],
            depends_on: Vec::new(),
            max_draw_calls: 10,
        });
        assert!(matches!(
            consume_graph(&graph, None, &caps()),
            Err(PlanError::ReadBeforeWrite(_))
        ));
    }

    #[test]
    fn software_adapter_caps_never_claim_timestamps() {
        let software = caps_for_adapter("llvmpipe", "Cpu", 1, 1, 1, true, 64);
        assert!(!software.timestamp_queries);
        let hardware = caps_for_adapter("Named GPU", "IntegratedGpu", 1, 1, 1, true, 64);
        assert!(hardware.timestamp_queries);
        let unmeasured = caps_for_adapter("Named GPU", "IntegratedGpu", 1, 1, 1, false, 64);
        assert!(!unmeasured.timestamp_queries);
    }

    #[test]
    fn no_diagnostics_means_zero_draws_not_invented() {
        let plan = consume_graph(&graph(), None, &caps()).unwrap();
        assert_eq!(plan.total_draw_calls, 0);
    }
}
