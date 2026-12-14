//! Phase H writer 3: real-surface enforcement for E+F
//! D13/D15/D20/D36/D44 (docs/mega/h-cdef-cells.md).
//!
//! Phase G counted these five dimensions zero: the logic in
//! `evidence3_ef_remaining` was a generic model driven by
//! per-workstream profile constants, never enforced on the
//! real surface. This module is the enforcement layer the
//! integrator mounts in front of the surface resolver: every
//! call goes through the real `resolve_surface` plan and the
//! real catalog row, and the five dimensions act on that
//! concrete plan --
//!
//! - D13: the serialized plan + caller state bytes are
//!   admitted against the workstream budget and stored in a
//!   bounded cache; over-budget state is denied, not stored.
//! - D15: each admitted/denied call is appended to a
//!   hash-chained provenance log whose input hash is over
//!   the actual plan canonical string and catalog refs.
//! - D20: the workstream's D20 evidence record is migrated
//!   v2 -> v3 through the catalog cell math on every call;
//!   wrong version/cell is rejected before admission.
//! - D36: telemetry exists only under opt-in, is queued in
//!   a bounded queue, and leaves only through an explicit
//!   sink flush (local transport interface; no network
//!   transport is claimed).
//! - D44: the exported record is built from real plan
//!   values and allowlist-redacted per privacy class; raw
//!   caller keys outside the allowlist never leave.
//!
//! New file only: integrator adds `pub mod
//! proof_cdef_enforce;` and routes panel/host surface
//! resolution through `SurfaceGate::enforce_surface`.
//! 0 cells closed by this branch alone; claimed pending
//! wiring + green CI: 5 dims x 40 = 200 cells.

use crate::evidence2_ef_catalog::{cell_for, row_for, ROWS};
use crate::evidence2_ef_surface::{resolve_surface, Env, Host, Mount, Plan};
use crate::evidence3_ef_cells::evidence_hash;
use crate::evidence3_ef_remaining::{
    budget_admission, chain_provenance, migrate_evidence_v2_to_v3, profile_for, redact_keys,
    telemetry_event, verify_provenance_chain, BoundedCache, CacheStats, EvidenceV3,
    ProvenanceRecord, TelemetryEvent,
};

/// Dimensions enforced here (Phase G zeroed exactly these
/// plus D16, which this slice does not claim).
pub const ENFORCED_DIMENSIONS: &[&str] = &["D13", "D15", "D20", "D36", "D44"];
/// Bounded telemetry queue: oldest events drop, counted.
pub const TELEMETRY_QUEUE_CAP: usize = 128;

fn host_label(host: Host) -> &'static str {
    match host {
        Host::Tauri => "tauri",
        Host::Browser => "browser",
        Host::Embed => "embed",
    }
}

fn mount_label(mount: Mount) -> &'static str {
    match mount {
        Mount::Panel => "panel",
        Mount::Readonly => "readonly",
        Mount::Blocked => "blocked",
    }
}

/// Canonical string of the real resolved plan + catalog row.
/// This -- not a profile constant -- is what D13 measures,
/// D15 hashes and the cache stores.
pub fn plan_canonical(ws: &str, env: &Env<'_>) -> Option<(Plan, String)> {
    let row = row_for(ws)?;
    let plan = resolve_surface(ws, env);
    let canonical = format!(
        "ws={} title={} subject={} panel={} role={} editable={} refs={} \
         host={} lang={} tier={} session={} xr={} mount={} code={} dir={} \
         rtl={} motion_ms={} fallback={}",
        row.id,
        row.title,
        row.subject,
        plan.panel,
        plan.role,
        row.editable,
        row.refs.join(","),
        host_label(env.host),
        env.lang,
        env.tier,
        env.session,
        env.xr_supported,
        mount_label(plan.mount),
        plan.code.unwrap_or("OK"),
        plan.dir,
        plan.rtl_mirrored,
        plan.motion_ms,
        plan.fallback,
    );
    Some((plan, canonical))
}

/// D20 wrapper: migrate this workstream's evidence record,
/// bound to the actual plan hash. Future versions and cells
/// that disagree with catalog math are rejected.
pub fn migrate_surface_evidence(
    ws: &str,
    version: u32,
    cell: u32,
    plan_hash: &str,
) -> Result<(EvidenceV3, String), String> {
    let migrated = migrate_evidence_v2_to_v3(version, ws, "D20", cell)?;
    let bound = evidence_hash(&[&migrated.hash, plan_hash, ws]);
    Ok((migrated, bound))
}

/// One enforced surface call: the real plan plus the proof
/// each dimension acted on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnforcedSurface {
    pub ws: String,
    pub mount: Mount,
    pub code: Option<&'static str>,
    pub panel: &'static str,
    /// D13: measured bytes (plan canonical + caller state).
    pub payload_bytes: usize,
    pub budget_bytes: usize,
    pub cache_key: String,
    /// D15: index + hash of this call in the provenance chain.
    pub provenance_index: usize,
    pub provenance_hash: String,
    pub plan_hash: String,
    /// D20: migrated v3 record hash bound to the plan.
    pub migrated_hash: String,
    /// D36: true when an event was queued (opt-in only).
    pub telemetry_queued: bool,
    /// D44: allowlist-redacted export record (key, value).
    pub export: Vec<(String, String)>,
}

/// D36 flush outcome through the caller's sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlushReport {
    pub delivered: usize,
    pub retained: usize,
}

/// Stateful enforcement gate. One gate per host surface;
/// cache, provenance chain and telemetry queue are bounded
/// or append-only by construction.
pub struct SurfaceGate {
    opt_in: bool,
    cache: BoundedCache,
    provenance_inputs: Vec<(String, String, String, String)>,
    telemetry_queue: Vec<TelemetryEvent>,
    telemetry_dropped: usize,
    denied: usize,
}

impl SurfaceGate {
    pub fn new(opt_in: bool) -> Self {
        Self::with_cache_caps(opt_in, 40, 256 * 1024)
    }

    pub fn with_cache_caps(opt_in: bool, cap_entries: usize, cap_bytes: usize) -> Self {
        SurfaceGate {
            opt_in,
            cache: BoundedCache::new(cap_entries, cap_bytes),
            provenance_inputs: Vec::new(),
            telemetry_queue: Vec::new(),
            telemetry_dropped: 0,
            denied: 0,
        }
    }

    pub fn cache_stats(&self) -> CacheStats {
        self.cache.stats()
    }

    pub fn denied_count(&self) -> usize {
        self.denied
    }

    pub fn telemetry_queued(&self) -> usize {
        self.telemetry_queue.len()
    }

    pub fn telemetry_dropped(&self) -> usize {
        self.telemetry_dropped
    }

    /// The D15 chain so far, rebuilt and verifiable.
    pub fn provenance_chain(&self) -> Vec<ProvenanceRecord> {
        let inputs: Vec<(&str, &str, &str, &str)> = self
            .provenance_inputs
            .iter()
            .map(|(a, b, c, d)| (a.as_str(), b.as_str(), c.as_str(), d.as_str()))
            .collect();
        chain_provenance(&inputs)
    }

    fn append_provenance(
        &mut self,
        ws: &str,
        actor_role: &str,
        input_hash: &str,
    ) -> (usize, String) {
        self.provenance_inputs.push((
            ws.to_string(),
            "D15".to_string(),
            actor_role.to_string(),
            input_hash.to_string(),
        ));
        let chain = self.provenance_chain();
        let last = chain.last().expect("just appended");
        (last.index, last.hash.clone())
    }

    /// Enforce D13/D15/D20/D36/D44 on one real surface call.
    /// `extra_state_bytes` is the caller's surface state on
    /// top of the plan; `raw_record` is caller data that
    /// D44 must redact before anything leaves the surface.
    /// Unknown workstreams and over-budget state are denied
    /// with a stable code and no cache/telemetry side effect
    /// (the denial itself is provenance-chained, D15).
    pub fn enforce_surface(
        &mut self,
        ws: &str,
        env: &Env<'_>,
        actor_role: &str,
        extra_state_bytes: usize,
        duration_ms: u64,
        raw_record: &[(&str, &str)],
    ) -> Result<EnforcedSurface, Vec<String>> {
        let Some(profile) = profile_for(ws) else {
            return Err(vec![format!(
                "EF_H_UNKNOWN_WORKSTREAM {ws}: use E01..E20 or F01..F20"
            )]);
        };
        let (plan, canonical) = plan_canonical(ws, env).expect("profile implies catalog row");
        let plan_hash = evidence_hash(&[&canonical, profile.telemetry_event]);
        let payload_bytes = canonical.len() + extra_state_bytes;
        let (admitted, budget_bytes) = budget_admission(ws, payload_bytes);
        if !admitted {
            self.denied += 1;
            let denied_hash = evidence_hash(&[&plan_hash, "denied", &payload_bytes.to_string()]);
            self.append_provenance(ws, actor_role, &denied_hash);
            return Err(vec![format!(
                "EF_H_BUDGET_EXCEEDED {ws}: {payload_bytes}B exceeds D13 budget {budget_bytes}B"
            )]);
        }
        // D20 before admission: a record that cannot migrate
        // through catalog math never reaches the surface.
        let d20_cell = cell_for(ws, "D20").expect("catalog cell");
        let (_migrated, migrated_hash) =
            migrate_surface_evidence(ws, 2, d20_cell, &plan_hash).map_err(|e| vec![e])?;
        // D13 bounded cache of the real plan.
        let cache_key = format!("{}|{}|{}|{}", ws, host_label(env.host), env.tier, env.lang);
        if !self.cache.put(&cache_key, &canonical, payload_bytes) {
            self.denied += 1;
            return Err(vec![format!(
                "EF_H_CACHE_REJECTED {ws}: {payload_bytes}B does not fit bounded cache"
            )]);
        }
        // D15 provenance over the actual plan.
        let (provenance_index, provenance_hash) =
            self.append_provenance(ws, actor_role, &plan_hash);
        // D36 opt-in telemetry into the bounded queue.
        let outcome = match plan.mount {
            Mount::Panel => "ok",
            Mount::Readonly => "readonly",
            Mount::Blocked => "blocked",
        };
        let mut telemetry_queued = false;
        if let Some(event) = telemetry_event(ws, self.opt_in, duration_ms, outcome) {
            if self.telemetry_queue.len() >= TELEMETRY_QUEUE_CAP {
                self.telemetry_queue.remove(0);
                self.telemetry_dropped += 1;
            }
            self.telemetry_queue.push(event);
            telemetry_queued = true;
        }
        // D44 export: real values, allowlist keys only. Raw
        // caller values survive only under allowed keys and
        // never override ws/code/cell.
        let raw_keys: Vec<&str> = raw_record.iter().map(|(k, _)| *k).collect();
        let allowed = redact_keys(ws, &raw_keys);
        let d44_cell = cell_for(ws, "D44").expect("catalog cell");
        let mut export: Vec<(String, String)> = Vec::new();
        for key in allowed {
            let value = match key {
                "ws" => ws.to_string(),
                "code" => plan.code.unwrap_or("OK").to_string(),
                "cell" => d44_cell.to_string(),
                "count" => "1".to_string(),
                "durationBucket" => {
                    if duration_ms < 100 {
                        "lt100ms".to_string()
                    } else if duration_ms < 1000 {
                        "lt1s".to_string()
                    } else if duration_ms < 10000 {
                        "lt10s".to_string()
                    } else {
                        "gte10s".to_string()
                    }
                }
                _ => continue,
            };
            if !export.iter().any(|(k, _)| k == key) {
                export.push((key.to_string(), value));
            }
        }
        // ws/count are in every privacy class allowlist; make
        // sure the export is never empty of identity.
        if !export.iter().any(|(k, _)| k == "ws") {
            export.insert(0, ("ws".to_string(), ws.to_string()));
        }
        Ok(EnforcedSurface {
            ws: ws.to_string(),
            mount: plan.mount,
            code: plan.code,
            panel: plan.panel,
            payload_bytes,
            budget_bytes,
            cache_key,
            provenance_index,
            provenance_hash,
            plan_hash,
            migrated_hash,
            telemetry_queued,
            export,
        })
    }

    /// D36 transport leg: deliver queued events through the
    /// caller's sink. Events the sink rejects stay queued
    /// for the next flush; nothing is delivered twice and
    /// nothing leaves without opt-in (queue stays empty).
    pub fn flush_telemetry(
        &mut self,
        sink: &mut dyn FnMut(&TelemetryEvent) -> bool,
    ) -> FlushReport {
        let mut retained = Vec::new();
        let mut delivered = 0;
        for event in self.telemetry_queue.drain(..) {
            if sink(&event) {
                delivered += 1;
            } else {
                retained.push(event);
            }
        }
        let report = FlushReport {
            delivered,
            retained: retained.len(),
        };
        self.telemetry_queue = retained;
        report
    }
}

/// Claimed-after-wiring cells: 5 dims x 40 workstreams.
pub fn claimed_cdef_cells() -> Vec<(String, &'static str, u32)> {
    let mut out = Vec::new();
    for row in ROWS {
        for dim in ENFORCED_DIMENSIONS {
            out.push((
                row.id.to_string(),
                *dim,
                cell_for(row.id, dim).expect("catalog cell"),
            ));
        }
    }
    out
}

/// Executed tutorial (D27-style walkthrough over the gate):
/// a new user resolves the surface, enforces it, flushes
/// telemetry to a local sink, exports redacted, migrates,
/// then sees over-budget and opt-out behaviour. Every step
/// runs the real code; `ok` is measured, not described.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialReport {
    pub ws: String,
    pub steps: Vec<(String, bool, String)>,
}

impl TutorialReport {
    pub fn all_ok(&self) -> bool {
        self.steps.iter().all(|(_, ok, _)| *ok)
    }
}

pub fn run_ef_tutorial(ws: &str) -> Result<TutorialReport, String> {
    let row = row_for(ws).ok_or_else(|| format!("unknown workstream {ws}"))?;
    let env = Env {
        host: Host::Tauri,
        lang: "en",
        reduced_motion: false,
        session: true,
        tier: "webgl2",
        xr_supported: false,
    };
    let mut steps: Vec<(String, bool, String)> = Vec::new();
    let mut gate = SurfaceGate::new(true);
    let enforced = gate
        .enforce_surface(
            ws,
            &env,
            "tutorial",
            128,
            42,
            &[("ws", ws), ("sceneText", "secret"), ("path", "/home/x")],
        )
        .map_err(|e| e.join("; "))?;
    steps.push((
        format!("resolve {} ({}) in the editor host", ws, row.title),
        enforced.panel == row.panel && enforced.mount == Mount::Panel,
        format!("panel={} mount=panel", enforced.panel),
    ));
    steps.push((
        "D13 plan state admitted within budget and cached".to_string(),
        enforced.payload_bytes <= enforced.budget_bytes && gate.cache_stats().entries == 1,
        format!("{}B of {}B", enforced.payload_bytes, enforced.budget_bytes),
    ));
    steps.push((
        "D15 provenance chain verifies".to_string(),
        verify_provenance_chain(&gate.provenance_chain()).is_empty(),
        format!(
            "index={} hash={}",
            enforced.provenance_index, enforced.provenance_hash
        ),
    ));
    steps.push((
        "D20 evidence migrated v2 -> v3 bound to plan".to_string(),
        !enforced.migrated_hash.is_empty(),
        enforced.migrated_hash.clone(),
    ));
    let mut delivered = 0usize;
    let flush = gate.flush_telemetry(&mut |_| {
        delivered += 1;
        true
    });
    steps.push((
        "D36 opt-in telemetry flushed to local sink".to_string(),
        enforced.telemetry_queued && flush.delivered == 1 && delivered == 1,
        format!("delivered={} retained={}", flush.delivered, flush.retained),
    ));
    steps.push((
        "D44 export redacts scene text and paths".to_string(),
        enforced
            .export
            .iter()
            .all(|(k, v)| k != "sceneText" && k != "path" && v != "secret"),
        format!(
            "export keys={:?}",
            enforced.export.iter().map(|(k, _)| k).collect::<Vec<_>>()
        ),
    ));
    let over = gate.enforce_surface(ws, &env, "tutorial", usize::MAX / 2, 42, &[]);
    steps.push((
        "D13 over-budget state is denied, not stored".to_string(),
        over.is_err() && gate.denied_count() == 1,
        over.err().map(|e| e.join("; ")).unwrap_or_default(),
    ));
    let mut opt_out = SurfaceGate::new(false);
    let quiet = opt_out
        .enforce_surface(ws, &env, "tutorial", 0, 42, &[])
        .map_err(|e| e.join("; "))?;
    steps.push((
        "D36 without opt-in no event exists".to_string(),
        !quiet.telemetry_queued && opt_out.telemetry_queued() == 0,
        "queue empty".to_string(),
    ));
    Ok(TutorialReport {
        ws: ws.to_string(),
        steps,
    })
}

/// Whole-surface audit: enforce all 40 workstreams in the
/// editor host, then in a sessionless browser where editable
/// surfaces must degrade to readonly through the same gate.
/// Empty return = every enforcement invariant held.
pub fn audit_cdef_enforcement() -> Vec<String> {
    let mut problems = Vec::new();
    let cells = claimed_cdef_cells();
    if cells.len() != 200 {
        problems.push(format!("claimed cells {} != 200", cells.len()));
    }
    let mut numbers: Vec<u32> = cells.iter().map(|(_, _, c)| *c).collect();
    numbers.sort_unstable();
    numbers.dedup();
    if numbers.len() != 200 {
        problems.push("claimed cells are not unique".to_string());
    }
    let tauri = Env {
        host: Host::Tauri,
        lang: "en",
        reduced_motion: false,
        session: true,
        tier: "webgl2",
        xr_supported: false,
    };
    let browser = Env {
        host: Host::Browser,
        lang: "bn",
        reduced_motion: true,
        session: false,
        tier: "webgl2",
        xr_supported: false,
    };
    let mut gate = SurfaceGate::new(true);
    for row in ROWS {
        match gate.enforce_surface(row.id, &tauri, "audit", 0, 10, &[("ws", row.id)]) {
            Ok(done) => {
                if done.mount != Mount::Panel {
                    problems.push(format!("{} tauri mount {:?} != panel", row.id, done.mount));
                }
                if done.payload_bytes > done.budget_bytes {
                    problems.push(format!("{} payload over budget admitted", row.id));
                }
            }
            Err(e) => problems.push(format!("{} tauri denied: {}", row.id, e.join("; "))),
        }
        match gate.enforce_surface(row.id, &browser, "audit", 0, 10, &[("ws", row.id)]) {
            Ok(done) => {
                if row.editable && done.mount == Mount::Panel {
                    problems.push(format!(
                        "{} editable surface stayed panel without session",
                        row.id
                    ));
                }
            }
            Err(e) => problems.push(format!("{} browser denied: {}", row.id, e.join("; "))),
        }
    }
    let stats = gate.cache_stats();
    if stats.entries > 40 || stats.bytes > 256 * 1024 {
        problems.push(format!("cache unbounded: {stats:?}"));
    }
    problems.extend(verify_provenance_chain(&gate.provenance_chain()));
    if gate.telemetry_queued() != 80 {
        problems.push(format!(
            "telemetry queued {} != 80 enforced calls",
            gate.telemetry_queued()
        ));
    }
    problems.sort();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tauri() -> Env<'static> {
        Env {
            host: Host::Tauri,
            lang: "en",
            reduced_motion: false,
            session: true,
            tier: "webgl2",
            xr_supported: false,
        }
    }

    #[test]
    fn audit_all_40_enforced_in_two_hosts() {
        assert_eq!(audit_cdef_enforcement(), Vec::<String>::new());
        assert_eq!(claimed_cdef_cells().len(), 200);
    }

    #[test]
    fn plan_canonical_is_real_per_workstream() {
        let (_, e01) = plan_canonical("E01", &tauri()).unwrap();
        let (_, f20) = plan_canonical("F20", &tauri()).unwrap();
        assert!(e01.contains("Viewport") && e01.contains("packViewport"));
        assert!(f20.contains("Web deployment"));
        assert_ne!(e01, f20);
        assert!(plan_canonical("Z99", &tauri()).is_none());
    }

    #[test]
    fn over_budget_denied_without_cache_or_telemetry() {
        let mut gate = SurfaceGate::new(true);
        let err = gate
            .enforce_surface("E11", &tauri(), "test", 600 * 1024, 10, &[])
            .unwrap_err();
        assert!(err[0].contains("EF_H_BUDGET_EXCEEDED"), "{err:?}");
        assert_eq!(gate.cache_stats().entries, 0);
        assert_eq!(gate.telemetry_queued(), 0);
        assert_eq!(gate.denied_count(), 1);
        // Denial is still provenance-chained and verifiable.
        assert_eq!(gate.provenance_chain().len(), 1);
        assert!(verify_provenance_chain(&gate.provenance_chain()).is_empty());
    }

    #[test]
    fn unknown_workstream_has_no_side_effects() {
        let mut gate = SurfaceGate::new(true);
        assert!(gate
            .enforce_surface("Z99", &tauri(), "t", 0, 1, &[])
            .is_err());
        assert_eq!(gate.cache_stats().entries, 0);
        assert_eq!(gate.provenance_chain().len(), 0);
        assert_eq!(gate.telemetry_queued(), 0);
    }

    #[test]
    fn telemetry_opt_in_queue_flush_retry_and_bound() {
        let mut gate = SurfaceGate::new(true);
        for _ in 0..3 {
            gate.enforce_surface("E01", &tauri(), "t", 0, 5, &[])
                .unwrap();
        }
        let first = gate.flush_telemetry(&mut |_| false);
        assert_eq!((first.delivered, first.retained), (0, 3));
        let second = gate.flush_telemetry(&mut |_| true);
        assert_eq!((second.delivered, second.retained), (3, 0));
        // Queue bound: oldest drop, counted, never unbounded.
        for _ in 0..(TELEMETRY_QUEUE_CAP + 5) {
            gate.enforce_surface("E01", &tauri(), "t", 0, 5, &[])
                .unwrap();
        }
        assert_eq!(gate.telemetry_queued(), TELEMETRY_QUEUE_CAP);
        assert_eq!(gate.telemetry_dropped(), 5);
        let mut quiet = SurfaceGate::new(false);
        quiet
            .enforce_surface("E01", &tauri(), "t", 0, 5, &[])
            .unwrap();
        assert_eq!(quiet.flush_telemetry(&mut |_| true).delivered, 0);
    }

    #[test]
    fn redaction_uses_real_values_and_drops_secrets() {
        let mut gate = SurfaceGate::new(false);
        let done = gate
            .enforce_surface(
                "E09",
                &tauri(),
                "t",
                0,
                5,
                &[
                    ("ws", "FORGED"),
                    ("code", "FORGED"),
                    ("cell", "1"),
                    ("scriptSource", "secret"),
                    ("path", "/home/x"),
                ],
            )
            .unwrap();
        assert!(done
            .export
            .iter()
            .all(|(_, v)| v != "FORGED" && v != "secret"));
        assert!(done.export.iter().any(|(k, v)| k == "ws" && v == "E09"));
    }

    #[test]
    fn migration_rejects_future_version_and_wrong_cell() {
        let cell = cell_for("E01", "D20").unwrap();
        assert!(migrate_surface_evidence("E01", 2, cell, "abc").is_ok());
        assert!(migrate_surface_evidence("E01", 3, cell, "abc").is_err());
        assert!(migrate_surface_evidence("E01", 2, cell + 1, "abc").is_err());
        assert!(migrate_surface_evidence("Z99", 2, cell, "abc").is_err());
    }

    #[test]
    fn provenance_tamper_and_reorder_detected() {
        let mut gate = SurfaceGate::new(false);
        gate.enforce_surface("E01", &tauri(), "t", 0, 5, &[])
            .unwrap();
        gate.enforce_surface("E02", &tauri(), "t", 0, 5, &[])
            .unwrap();
        let mut chain = gate.provenance_chain();
        chain[0].input_hash = "tampered".to_string();
        assert!(!verify_provenance_chain(&chain).is_empty());
        let mut swapped = gate.provenance_chain();
        swapped.swap(0, 1);
        assert!(!verify_provenance_chain(&swapped).is_empty());
    }

    #[test]
    fn tutorial_executed_for_all_40() {
        for row in ROWS {
            let report = run_ef_tutorial(row.id).unwrap();
            assert!(report.all_ok(), "{}: {:?}", row.id, report.steps);
            assert_eq!(report.steps.len(), 8);
        }
        assert!(run_ef_tutorial("Z99").is_err());
    }
}
