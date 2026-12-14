//! Real frame timing execution (RM-0177, RM-0732).
//!
//! The data plans in `exec_gpu_plan` / `host_timestamp` decide
//! slot allocation and tick decoding; this module owns the
//! actual wgpu objects in the render path: a timestamp
//! `QuerySet` per command encoder, `timestamp_writes` on every
//! render pass, query resolve + staging readback, and CPU
//! `Instant` phase timings (prepare / culling / upload /
//! draw-encode / readback) measured around the real stages in
//! both the legacy (`lib.rs`) and advanced (`advanced.rs`)
//! paths.
//!
//! Honesty rules: when the adapter/device lacks
//! `TIMESTAMP_QUERY`, GPU pass times are `None` — never
//! estimated — and the render still succeeds. A broken
//! measurement (resolve/readback failure, end tick before
//! begin tick, non-positive period) also degrades to `None`
//! with a note instead of failing the frame. Software
//! adapters (llvmpipe/lavapipe in CI) are labelled as such so
//! their numbers cannot be quoted as GPU performance.

use std::sync::mpsc;
use std::time::Instant;

use serde::Serialize;

use crate::exec_gpu_plan::{plan_timestamps, DeviceCaps};
use crate::host_timestamp::{decode_timestamps, gpu_frame_total, query_set_spec, TimestampDecode};
use crate::{LoadedAssets, RenderError, RenderedFrame, Renderer};
use rm_core::Project;

/// CPU wall-clock phase timings for one rendered frame, in
/// milliseconds. `upload_ms` is the accumulated time inside
/// `queue.write_buffer` staging copies (`Renderer::pooled_buffer`);
/// `draw_encode_ms` is pass-encoding time with upload time
/// subtracted so the phases do not double-count.
/// `readback_ms` covers submit + device poll wait + map +
/// row unpadding, so it includes waiting for GPU completion.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct CpuPhaseTimings {
    pub prepare_ms: f64,
    pub culling_ms: f64,
    pub upload_ms: f64,
    pub draw_encode_ms: f64,
    pub readback_ms: f64,
    pub total_ms: f64,
}

/// One render pass in the per-pass breakdown (RM-0732).
/// `gpu_ms` is `None` when timestamp queries are unsupported
/// or the measurement failed; it is never synthesized.
#[derive(Debug, Clone, Serialize)]
pub struct PassTimingEntry {
    pub name: String,
    pub cpu_encode_ms: f64,
    pub gpu_ms: Option<f64>,
}

/// Per-frame timing report exposed for the performance
/// overlay (RM-0732): CPU phases, per-pass CPU encode and
/// GPU times, adapter identity, and honesty notes.
#[derive(Debug, Clone, Serialize)]
pub struct FrameTimingReport {
    pub adapter: String,
    pub backend: String,
    pub device_type: String,
    /// True for llvmpipe/lavapipe-style software adapters:
    /// timings describe CPU software rendering, not a GPU.
    pub software_adapter: bool,
    pub gpu_timestamps_supported: bool,
    /// Which render path produced the frame: "legacy" or
    /// "advanced".
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub cpu: CpuPhaseTimings,
    pub passes: Vec<PassTimingEntry>,
    /// Sum of measured GPU pass times; `None` when no pass
    /// was measured. A partial sum (some passes unmeasured)
    /// is flagged in `notes`.
    pub gpu_measured_ms: Option<f64>,
    pub notes: Vec<String>,
}

impl FrameTimingReport {
    /// JSON form for overlays, logs and manifests.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Human-readable overlay lines (RM-0732).
    pub fn overlay_lines(&self) -> Vec<String> {
        let label = if self.software_adapter {
            "llvmpipe/software Vulkan — not GPU performance"
        } else {
            "hardware GPU"
        };
        let mut lines = vec![format!(
            "frame {}x{} [{}] adapter={} ({}/{})",
            self.width, self.height, label, self.adapter, self.backend, self.device_type
        )];
        lines.push(format!(
            "cpu prepare={:.3}ms culling={:.3}ms upload={:.3}ms draw_encode={:.3}ms readback={:.3}ms total={:.3}ms",
            self.cpu.prepare_ms,
            self.cpu.culling_ms,
            self.cpu.upload_ms,
            self.cpu.draw_encode_ms,
            self.cpu.readback_ms,
            self.cpu.total_ms
        ));
        for pass in &self.passes {
            match pass.gpu_ms {
                Some(ms) => lines.push(format!(
                    "pass {} gpu={ms:.3}ms cpu_encode={:.3}ms",
                    pass.name, pass.cpu_encode_ms
                )),
                None => lines.push(format!(
                    "pass {} gpu=unmeasured cpu_encode={:.3}ms",
                    pass.name, pass.cpu_encode_ms
                )),
            }
        }
        match self.gpu_measured_ms {
            Some(ms) => lines.push(format!("gpu_measured_total={ms:.3}ms")),
            None => lines.push("gpu_measured_total=unmeasured".to_string()),
        }
        for note in &self.notes {
            lines.push(format!("note: {note}"));
        }
        lines
    }
}

impl Renderer {
    /// Timing report for the most recently rendered frame
    /// (RM-0177/RM-0732), or `None` before the first render.
    pub fn last_frame_timing(&self) -> Option<FrameTimingReport> {
        self.last_timing.borrow().clone()
    }

    /// Whether this device was created with
    /// `TIMESTAMP_QUERY` enabled (adapter advertised it).
    pub fn gpu_timestamps_supported(&self) -> bool {
        self.timestamp_supported
    }

    /// Render one frame and return it with its timing report.
    pub fn render_frame_timed(
        &self,
        project: &Project,
        assets: &LoadedAssets,
        frame: u64,
        width: u32,
        height: u32,
    ) -> Result<(RenderedFrame, FrameTimingReport), RenderError> {
        let rendered = self.render_frame_with_assets(project, assets, frame, width, height)?;
        let report = self.last_frame_timing().ok_or_else(|| {
            RenderError::Readback("render completed without a timing report".into())
        })?;
        Ok((rendered, report))
    }

    pub(crate) fn reset_upload_timer(&self) {
        self.upload_accum.set(std::time::Duration::ZERO);
    }

    pub(crate) fn upload_ms(&self) -> f64 {
        self.upload_accum.get().as_secs_f64() * 1000.0
    }

    pub(crate) fn store_timing(&self, report: FrameTimingReport) {
        *self.last_timing.borrow_mut() = Some(report);
    }

    pub(crate) fn timing_report_shell(
        &self,
        path: &str,
        width: u32,
        height: u32,
    ) -> FrameTimingReport {
        let info = self.adapter_info();
        FrameTimingReport {
            adapter: info.name.clone(),
            backend: info.backend.clone(),
            device_type: info.device_type.clone(),
            software_adapter: info.device_type.eq_ignore_ascii_case("cpu"),
            gpu_timestamps_supported: self.timestamp_supported,
            path: path.to_string(),
            width,
            height,
            cpu: CpuPhaseTimings::default(),
            passes: Vec::new(),
            gpu_measured_ms: None,
            notes: Vec::new(),
        }
    }
}

/// Finish a report: attach passes, derive the measured GPU
/// total, and record partial-measurement honesty notes.
pub(crate) fn finish_report(
    mut report: FrameTimingReport,
    cpu: CpuPhaseTimings,
    passes: Vec<PassTimingEntry>,
) -> FrameTimingReport {
    let measured: Vec<f64> = passes.iter().filter_map(|p| p.gpu_ms).collect();
    if !report.gpu_timestamps_supported {
        report
            .notes
            .push("adapter/device lacks TIMESTAMP_QUERY; gpu_ms is honestly absent".into());
    } else if measured.is_empty() && !passes.is_empty() {
        report
            .notes
            .push("timestamp queries supported but no pass produced a measurement".into());
    } else if measured.len() < passes.len() {
        report.notes.push(format!(
            "gpu total covers {} of {} passes; the rest were unmeasured",
            measured.len(),
            passes.len()
        ));
    }
    report.gpu_measured_ms = if measured.is_empty() {
        None
    } else {
        Some(measured.iter().sum())
    };
    report.cpu = cpu;
    report.passes = passes;
    report
}

/// Timestamp query set for one command encoder. Passes are
/// registered as they are encoded (shadow/scene/post counts
/// vary), up to a fixed slot capacity decided up front by
/// `exec_gpu_plan::plan_timestamps` semantics: two slots
/// (begin/end) per measured pass.
pub(crate) struct GpuPassTimer {
    supported: bool,
    capacity_passes: usize,
    query_set: Option<wgpu::QuerySet>,
    resolve_buffer: Option<wgpu::Buffer>,
    staging_buffer: Option<wgpu::Buffer>,
    names: Vec<String>,
    resolved: bool,
}

impl GpuPassTimer {
    pub(crate) fn new(renderer: &Renderer, capacity_passes: usize) -> GpuPassTimer {
        let supported = renderer.timestamp_supported && capacity_passes > 0;
        if !supported {
            return GpuPassTimer {
                supported: false,
                capacity_passes,
                query_set: None,
                resolve_buffer: None,
                staging_buffer: None,
                names: Vec::new(),
                resolved: false,
            };
        }
        let slots = capacity_passes * 2;
        let query_set = renderer.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("rustmotion pass timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: slots as u32,
        });
        let bytes = (slots as u64) * 8;
        let resolve_buffer = renderer.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rustmotion timestamp resolve"),
            size: bytes,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let staging_buffer = renderer.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rustmotion timestamp staging"),
            size: bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        GpuPassTimer {
            supported: true,
            capacity_passes,
            query_set: Some(query_set),
            resolve_buffer: Some(resolve_buffer),
            staging_buffer: Some(staging_buffer),
            names: Vec::new(),
            resolved: false,
        }
    }

    /// Register a pass about to be encoded and return its
    /// `timestamp_writes`. `None` (pass unmeasured) when
    /// unsupported or over capacity — encoding proceeds
    /// either way.
    pub(crate) fn register(&mut self, name: &str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let index = self.names.len();
        self.names.push(name.to_string());
        if !self.supported || index >= self.capacity_passes {
            return None;
        }
        self.query_set
            .as_ref()
            .map(|query_set| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: Some((index * 2) as u32),
                end_of_pass_write_index: Some((index * 2 + 1) as u32),
            })
    }

    /// Encode query resolve + copy to the mappable staging
    /// buffer. Must run on the same encoder, after the last
    /// registered pass and before submit.
    pub(crate) fn resolve_into(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if self.resolved {
            return;
        }
        self.resolved = true;
        let (Some(query_set), Some(resolve), Some(staging)) = (
            self.query_set.as_ref(),
            self.resolve_buffer.as_ref(),
            self.staging_buffer.as_ref(),
        ) else {
            return;
        };
        // Resolve only slots a pass actually wrote:
        // resolving unwritten queries is a validation error
        // on some implementations. The staging copy still
        // moves the whole buffer; unwritten tail bytes are
        // ignored by the decoder.
        let written = (self.names.len().min(self.capacity_passes) * 2) as u32;
        if written == 0 {
            return;
        }
        encoder.resolve_query_set(query_set, 0..written, resolve, 0);
        encoder.copy_buffer_to_buffer(resolve, 0, staging, 0, (self.capacity_passes as u64) * 16);
    }

    /// Read back resolved ticks (after the encoder was
    /// submitted and the device polled) and decode them via
    /// `host_timestamp::decode_timestamps`. Any failure
    /// degrades to unmeasured entries plus a note; this never
    /// fails the frame.
    pub(crate) fn read(
        self,
        renderer: &Renderer,
        cpu_encode_ms: &[f64],
    ) -> (Vec<PassTimingEntry>, Option<String>) {
        let unmeasured = |names: &[String]| -> Vec<PassTimingEntry> {
            names
                .iter()
                .enumerate()
                .map(|(i, name)| PassTimingEntry {
                    name: name.clone(),
                    cpu_encode_ms: cpu_encode_ms.get(i).copied().unwrap_or(0.0),
                    gpu_ms: None,
                })
                .collect()
        };
        if self.names.is_empty() {
            return (Vec::new(), None);
        }
        if !self.supported {
            return (unmeasured(&self.names), None);
        }
        let Some(staging) = self.staging_buffer.as_ref() else {
            return (
                unmeasured(&self.names),
                Some("timestamp staging buffer missing".into()),
            );
        };
        let ticks = match read_staging_ticks(renderer, staging) {
            Ok(ticks) => ticks,
            Err(note) => return (unmeasured(&self.names), Some(note)),
        };
        let caps = DeviceCaps {
            max_transient_bytes: 0,
            max_draw_calls: 0,
            max_passes: 0,
            timestamp_queries: true,
            max_timestamp_slots: self.capacity_passes * 2,
        };
        let plan = plan_timestamps(&self.names, &caps);
        let spec = query_set_spec(&plan);
        if !spec.supported {
            return (unmeasured(&self.names), None);
        }
        let period_ns = renderer.queue.get_timestamp_period() as f64;
        let cpu: Vec<f64> = (0..self.names.len())
            .map(|i| cpu_encode_ms.get(i).copied().unwrap_or(0.0))
            .collect();
        match decode_timestamps(&plan, &self.names, &ticks, period_ns, &cpu) {
            TimestampDecode::Records(records) => {
                let total = gpu_frame_total(&records);
                let note = if total.unmeasured_passes > 0 {
                    Some(format!(
                        "{} pass(es) exceeded the timestamp slot capacity and are unmeasured",
                        total.unmeasured_passes
                    ))
                } else {
                    None
                };
                let entries = records
                    .into_iter()
                    .map(|record| PassTimingEntry {
                        name: record.pass,
                        cpu_encode_ms: record.cpu_submit_ms,
                        gpu_ms: record.gpu_ms,
                    })
                    .collect();
                (entries, note)
            }
            TimestampDecode::Invalid(problems) => (
                unmeasured(&self.names),
                Some(format!(
                    "timestamp measurement invalid, reported unmeasured: {}",
                    problems.join("; ")
                )),
            ),
        }
    }
}

fn read_staging_ticks(renderer: &Renderer, staging: &wgpu::Buffer) -> Result<Vec<u64>, String> {
    let slice = staging.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    renderer
        .device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| format!("timestamp readback poll failed: {e}"))?;
    rx.recv()
        .map_err(|_| "timestamp map channel closed".to_string())?
        .map_err(|e| format!("timestamp map failed: {e}"))?;
    let mapped = slice
        .get_mapped_range()
        .map_err(|e| format!("timestamp mapped range failed: {e}"))?;
    let ticks: Vec<u64> = mapped
        .chunks_exact(8)
        .map(|chunk| u64::from_le_bytes(chunk.try_into().expect("8-byte chunk")))
        .collect();
    drop(mapped);
    staging.unmap();
    Ok(ticks)
}

/// Milliseconds elapsed since `start` (CPU phase helper).
pub(crate) fn elapsed_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shot_compare::tests::simple_scene;

    #[test]
    fn report_json_and_overlay_are_honest_when_unmeasured() {
        let report = finish_report(
            FrameTimingReport {
                adapter: "llvmpipe".into(),
                backend: "Vulkan".into(),
                device_type: "Cpu".into(),
                software_adapter: true,
                gpu_timestamps_supported: false,
                path: "legacy".into(),
                width: 64,
                height: 64,
                cpu: CpuPhaseTimings::default(),
                passes: Vec::new(),
                gpu_measured_ms: None,
                notes: Vec::new(),
            },
            CpuPhaseTimings {
                prepare_ms: 1.0,
                culling_ms: 0.1,
                upload_ms: 0.2,
                draw_encode_ms: 0.3,
                readback_ms: 0.4,
                total_ms: 2.0,
            },
            vec![PassTimingEntry {
                name: "scene".into(),
                cpu_encode_ms: 0.3,
                gpu_ms: None,
            }],
        );
        assert_eq!(report.gpu_measured_ms, None);
        let json: serde_json::Value =
            serde_json::from_str(&report.to_json()).expect("report JSON parses");
        assert_eq!(json["passes"][0]["gpu_ms"], serde_json::Value::Null);
        assert_eq!(json["cpu"]["upload_ms"], 0.2);
        let lines = report.overlay_lines();
        assert!(lines[0].contains("not GPU performance"), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("gpu=unmeasured")));
    }

    #[test]
    fn gpu_render_produces_cpu_phases_and_pass_breakdown() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping GPU timing test, no fallback adapter: {error}");
                return;
            }
        };
        let project = simple_scene();
        let (frame, report) = renderer
            .render_frame_timed(&project, &LoadedAssets::empty(), 0, 96, 96)
            .expect("timed render");
        assert_eq!((frame.width, frame.height), (96, 96));
        assert_eq!(report.path, "legacy");
        assert!(report.cpu.total_ms > 0.0);
        assert!(report.cpu.readback_ms >= 0.0);
        assert_eq!(report.passes.len(), 1);
        assert_eq!(report.passes[0].name, "scene");
        if report.gpu_timestamps_supported {
            // llvmpipe may or may not expose usable ticks; a
            // present measurement must be finite/non-negative,
            // an absent one must carry an explanatory note.
            match report.passes[0].gpu_ms {
                Some(ms) => assert!(ms.is_finite() && ms >= 0.0, "gpu_ms {ms}"),
                None => assert!(!report.notes.is_empty(), "{report:?}"),
            }
        } else {
            assert_eq!(report.passes[0].gpu_ms, None);
            assert_eq!(report.gpu_measured_ms, None);
        }
        let json: serde_json::Value =
            serde_json::from_str(&report.to_json()).expect("timing JSON parses");
        assert_eq!(json["passes"][0]["name"], "scene");
        assert!(renderer.last_frame_timing().is_some());
    }

    #[test]
    fn advanced_render_reports_shadow_scene_post_passes() {
        let renderer = match Renderer::new(true) {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("skipping advanced timing GPU test: {error}");
                return;
            }
        };
        let mut project = simple_scene();
        project.look.pbr_enabled = true;
        project.look.bloom.enabled = true;
        if let Some(light) = project.lights.directional.as_mut() {
            light.cast_shadow = true;
        }
        let (_frame, report) = renderer
            .render_frame_timed(&project, &LoadedAssets::empty(), 0, 96, 96)
            .expect("advanced timed render");
        assert_eq!(report.path, "advanced");
        let names: Vec<&str> = report.passes.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"shadow"), "{names:?}");
        assert!(names.contains(&"scene"), "{names:?}");
        assert!(names.contains(&"post"), "{names:?}");
        assert!(report.cpu.culling_ms >= 0.0);
        assert!(report.cpu.total_ms > 0.0);
        for pass in &report.passes {
            if let Some(ms) = pass.gpu_ms {
                assert!(ms.is_finite() && ms >= 0.0, "{} gpu_ms {ms}", pass.name);
            }
        }
        if !report.gpu_timestamps_supported {
            assert!(report.passes.iter().all(|p| p.gpu_ms.is_none()));
        }
    }
}
