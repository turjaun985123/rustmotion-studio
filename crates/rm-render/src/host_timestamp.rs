//! Phase D: wgpu timestamp-query plan consumer (RM-1804
//! execution leg, C19/C20 x D16/D21).
//!
//! `exec_gpu_plan::plan_timestamps` allocates slots; this
//! module turns that allocation into the exact wgpu objects
//! the renderer creates — query-set size, resolve-buffer
//! bytes, per-pass `timestamp_writes` indices — as data, and
//! decodes the resolved `u64` ticks back into
//! `rm_core::perf_stats::PassTimingRecord`s. The renderer
//! owns the device/queue calls; every index, byte count and
//! tick conversion is decided and tested here, so the wgpu
//! wiring at integration is transcription, not design.
//!
//! Honesty rules: unsupported device or slot-cap overflow
//! yields `gpu_ms: None` records (never estimated), a zero
//! timestamp period is Invalid, end-before-begin ticks are
//! reported as a broken measurement, and software-adapter
//! timings are labelled llvmpipe in every report line.

use crate::exec_gpu_plan::TimestampPlan;
use rm_core::perf_stats::PassTimingRecord;

/// wgpu query-set creation parameters, as data:
/// `QuerySetDescriptor { ty: QueryType::Timestamp, count }`
/// plus the resolve destination (`count * 8` bytes, query
/// results are `u64`) and readback staging size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuerySetSpec {
    pub count: usize,
    pub resolve_bytes: u64,
    pub supported: bool,
}

pub fn query_set_spec(plan: &TimestampPlan) -> QuerySetSpec {
    QuerySetSpec {
        count: plan.slots_used,
        resolve_bytes: (plan.slots_used as u64).saturating_mul(8),
        supported: plan.supported && plan.slots_used > 0,
    }
}

/// Per-pass `RenderPassTimestampWrites` indices, in pass
/// order. `None` = pass unmeasured (unsupported or over cap).
pub fn timestamp_writes(plan: &TimestampPlan, pass_order: &[String]) -> Vec<Option<(u32, u32)>> {
    pass_order
        .iter()
        .map(|name| {
            plan.measured_passes
                .iter()
                .position(|measured| measured == name)
                .map(|index| ((index * 2) as u32, (index * 2 + 1) as u32))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub enum TimestampDecode {
    Records(Vec<PassTimingRecord>),
    Invalid(Vec<String>),
}

/// Decode resolved timestamp ticks into pass timing records.
/// `ticks` is the resolve buffer contents (one `u64` per
/// slot), `period_ns` is `Queue::get_timestamp_period()`,
/// `cpu_submit_ms` aligns with `pass_order` (encode time the
/// renderer already measures). Unmeasured passes keep
/// `gpu_ms: None` with `timestamps_supported` reflecting the
/// device, matching `PassTimingRecord::validate` — except a
/// supported-but-over-cap pass, which is recorded with
/// `timestamps_supported: false` for that pass because no
/// measurement exists for it.
pub fn decode_timestamps(
    plan: &TimestampPlan,
    pass_order: &[String],
    ticks: &[u64],
    period_ns: f64,
    cpu_submit_ms: &[f64],
) -> TimestampDecode {
    let mut problems = Vec::new();
    if plan.supported && (!period_ns.is_finite() || period_ns <= 0.0) {
        problems.push(format!("timestamp period {period_ns}ns is not positive"));
    }
    if ticks.len() < plan.slots_used {
        problems.push(format!(
            "resolve buffer has {} ticks, plan needs {}",
            ticks.len(),
            plan.slots_used
        ));
    }
    if cpu_submit_ms.len() != pass_order.len() {
        problems.push(format!(
            "cpu_submit_ms has {} entries for {} passes",
            cpu_submit_ms.len(),
            pass_order.len()
        ));
    }
    if !problems.is_empty() {
        return TimestampDecode::Invalid(problems);
    }
    let writes = timestamp_writes(plan, pass_order);
    let mut records = Vec::with_capacity(pass_order.len());
    for (index, name) in pass_order.iter().enumerate() {
        let record = match writes[index] {
            Some((begin, end)) => {
                let begin_tick = ticks[begin as usize];
                let end_tick = ticks[end as usize];
                if end_tick < begin_tick {
                    return TimestampDecode::Invalid(vec![format!(
                        "pass {name}: end tick {end_tick} before begin tick {begin_tick}"
                    )]);
                }
                let gpu_ms = (end_tick - begin_tick) as f64 * period_ns / 1_000_000.0;
                PassTimingRecord {
                    pass: name.clone(),
                    gpu_ms: Some(gpu_ms),
                    cpu_submit_ms: cpu_submit_ms[index],
                    timestamps_supported: true,
                }
            }
            None => PassTimingRecord {
                pass: name.clone(),
                gpu_ms: None,
                cpu_submit_ms: cpu_submit_ms[index],
                timestamps_supported: false,
            },
        };
        if let Err(error) = record.validate() {
            return TimestampDecode::Invalid(vec![error]);
        }
        records.push(record);
    }
    TimestampDecode::Records(records)
}

/// Frame GPU total from decoded records: sum of measured
/// passes only, with the unmeasured count beside it so a
/// partial total cannot be read as a whole-frame time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuFrameTotal {
    pub measured_ms: f64,
    pub measured_passes: usize,
    pub unmeasured_passes: usize,
}

pub fn gpu_frame_total(records: &[PassTimingRecord]) -> GpuFrameTotal {
    let mut total = GpuFrameTotal {
        measured_ms: 0.0,
        measured_passes: 0,
        unmeasured_passes: 0,
    };
    for record in records {
        match record.gpu_ms {
            Some(ms) => {
                total.measured_ms += ms;
                total.measured_passes += 1;
            }
            None => total.unmeasured_passes += 1,
        }
    }
    total
}

/// Report lines with the environment label mandatory:
/// `software_adapter` true prints the llvmpipe label so CI
/// numbers cannot be quoted as GPU pass timings.
pub fn timing_report_lines(records: &[PassTimingRecord], software_adapter: bool) -> Vec<String> {
    let label = if software_adapter {
        "llvmpipe/software Vulkan — not GPU performance"
    } else {
        "hardware GPU (caller-measured)"
    };
    let mut lines = vec![format!("pass timings [{label}]")];
    for record in records {
        match record.gpu_ms {
            Some(ms) => lines.push(format!(
                "pass {} gpu={ms:.3}ms cpu_submit={:.3}ms",
                record.pass, record.cpu_submit_ms
            )),
            None => lines.push(format!(
                "pass {} gpu=unmeasured cpu_submit={:.3}ms",
                record.pass, record.cpu_submit_ms
            )),
        }
    }
    let total = gpu_frame_total(records);
    lines.push(format!(
        "gpu_total measured={:.3}ms measured_passes={} unmeasured_passes={}",
        total.measured_ms, total.measured_passes, total.unmeasured_passes
    ));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec_gpu_plan::{plan_timestamps, DeviceCaps};

    fn caps(supported: bool, slots: usize) -> DeviceCaps {
        DeviceCaps {
            max_transient_bytes: 0,
            max_draw_calls: 0,
            max_passes: 0,
            timestamp_queries: supported,
            max_timestamp_slots: slots,
        }
    }

    fn names() -> Vec<String> {
        ["shadow", "main", "post"]
            .iter()
            .map(|name| name.to_string())
            .collect()
    }

    #[test]
    fn query_set_spec_sizes_resolve_buffer() {
        let plan = plan_timestamps(&names(), &caps(true, 4));
        let spec = query_set_spec(&plan);
        assert_eq!(spec.count, 4);
        assert_eq!(spec.resolve_bytes, 32);
        assert!(spec.supported);
        let unsupported = plan_timestamps(&names(), &caps(false, 4));
        assert!(!query_set_spec(&unsupported).supported);
        assert_eq!(query_set_spec(&unsupported).resolve_bytes, 0);
    }

    #[test]
    fn writes_indices_follow_measured_order() {
        let plan = plan_timestamps(&names(), &caps(true, 4));
        assert_eq!(
            timestamp_writes(&plan, &names()),
            vec![Some((0, 1)), Some((2, 3)), None]
        );
    }

    #[test]
    fn decode_ticks_to_ms_with_unmeasured_honesty() {
        let plan = plan_timestamps(&names(), &caps(true, 4));
        // period 1000ns: shadow 2000 ticks = 2ms, main 500 = 0.5ms.
        let ticks = [1000u64, 3000, 3000, 3500];
        let decoded = decode_timestamps(&plan, &names(), &ticks, 1000.0, &[0.1, 0.2, 0.05]);
        let TimestampDecode::Records(records) = decoded else {
            panic!("expected records");
        };
        assert_eq!(records[0].gpu_ms, Some(2.0));
        assert_eq!(records[1].gpu_ms, Some(0.5));
        assert_eq!(records[2].gpu_ms, None);
        assert!(!records[2].timestamps_supported);
        let total = gpu_frame_total(&records);
        assert_eq!(total.measured_ms, 2.5);
        assert_eq!(total.unmeasured_passes, 1);
        let lines = timing_report_lines(&records, true);
        assert!(lines[0].contains("not GPU performance"));
        assert!(lines.iter().any(|line| line.contains("gpu=unmeasured")));
    }

    #[test]
    fn unsupported_device_decodes_all_unmeasured() {
        let plan = plan_timestamps(&names(), &caps(false, 64));
        let decoded = decode_timestamps(&plan, &names(), &[], 0.0, &[0.1, 0.2, 0.05]);
        let TimestampDecode::Records(records) = decoded else {
            panic!("expected records");
        };
        assert!(records.iter().all(|record| record.gpu_ms.is_none()));
    }

    #[test]
    fn broken_measurements_are_invalid() {
        let plan = plan_timestamps(&names(), &caps(true, 6));
        // End before begin.
        let ticks = [500u64, 100, 0, 0, 0, 0];
        assert!(matches!(
            decode_timestamps(&plan, &names(), &ticks, 1000.0, &[0.0, 0.0, 0.0]),
            TimestampDecode::Invalid(_)
        ));
        // Zero period on a supported device.
        assert!(matches!(
            decode_timestamps(&plan, &names(), &ticks, 0.0, &[0.0, 0.0, 0.0]),
            TimestampDecode::Invalid(_)
        ));
        // Short resolve buffer.
        assert!(matches!(
            decode_timestamps(&plan, &names(), &[1, 2], 1000.0, &[0.0, 0.0, 0.0]),
            TimestampDecode::Invalid(_)
        ));
        // Misaligned cpu submit times.
        assert!(matches!(
            decode_timestamps(&plan, &names(), &ticks, 1000.0, &[0.0]),
            TimestampDecode::Invalid(_)
        ));
    }
}
