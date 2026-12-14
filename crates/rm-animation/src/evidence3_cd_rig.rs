//! Phase G writer 2: golden hash recording + measured bench
//! generation for the 9 domain-D workstreams whose producers
//! live in rm-animation (D05, D08-D14, D19), plus remaining
//! dimension evidence for those workstreams.
//!
//! rm-animation cannot depend on rm-render, so the manifest
//! model and bench judge are mirrored here in the same text
//! format and honesty shape as `evidence3_cd_golden` /
//! `evidence3_cd_bench` (schema 1, hash+length records only,
//! provenance, update gate, legacy schema-0 migration, software
//! label enforced). The other 31 C+D producers record from
//! rm-render; together they cover all 40. Manifests from both
//! crates share the header/record format so the integrator can
//! concatenate record lines under one header.
//!
//! Claimed after wiring + green CI: D15 provenance, D20
//! versioning/migration, D22 integration, D24 property sweeps,
//! D27 executable tutorials, D49 proof artifact for the 9
//! workstreams, minus D13 D24 (Phase B prior). D14 measured
//! crowd samples strengthen its Phase B cost-model D12 cell and
//! are not re-claimed as a new cell. Honest range in
//! docs/mega/g-cd-cells.md. 0 cells closed by this pack: not
//! wired, no test run locally, no hash or perf number stated.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::evidence2_cd_rig::{
    cd2_rig_fnv, produce_cd2_rig_golden, Cd2RigGoldenRow, CD2_RIG_PRODUCER_WS,
};

pub const CD3_RIG_GOLDEN_SCHEMA: u32 = 1;
pub const CD3_RIG_PRODUCER_VERSION: u32 = 2;
pub const CD3_RIG_CI_ENVIRONMENT: &str =
    "ci-software (llvmpipe class) - not GPU performance";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd3RigGoldenRecord {
    pub ws: String,
    pub id: String,
    pub hash: u64,
    pub canonical_len: usize,
    pub table_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd3RigGoldenManifest {
    pub schema_version: u32,
    pub producer_version: u32,
    pub git_commit: String,
    pub environment: String,
    pub records: Vec<Cd3RigGoldenRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cd3RigGoldenVerdict {
    Match,
    Drift {
        changed: Vec<String>,
        missing: Vec<String>,
        extra: Vec<String>,
    },
    Invalid(Vec<String>),
}

fn is_hex_commit(commit: &str) -> bool {
    (7..=40).contains(&commit.len()) && commit.chars().all(|c| c.is_ascii_hexdigit())
}

/// Record a manifest from the 9 rig producer rows. Sorted by
/// producer id; duplicates and empty provenance rejected;
/// canonical strings never stored (hash + length only).
pub fn record_cd3_rig_manifest(
    rows: &[Cd2RigGoldenRow],
    git_commit: &str,
    environment: &str,
) -> Result<Cd3RigGoldenManifest, Vec<String>> {
    let mut problems = Vec::new();
    if rows.is_empty() {
        problems.push("no producer rows to record".to_string());
    }
    if git_commit.trim().is_empty() {
        problems.push("empty git_commit provenance".to_string());
    }
    if environment.trim().is_empty() {
        problems.push("empty environment label".to_string());
    }
    let mut records: Vec<Cd3RigGoldenRecord> = rows
        .iter()
        .map(|r| Cd3RigGoldenRecord {
            ws: r.ws.to_string(),
            id: r.id.to_string(),
            hash: r.hash,
            canonical_len: r.canonical.len(),
            table_only: false,
        })
        .collect();
    records.sort_by(|a, b| a.id.cmp(&b.id));
    for pair in records.windows(2) {
        if pair[0].id == pair[1].id {
            problems.push(format!("duplicate producer id {}", pair[0].id));
        }
    }
    for r in &records {
        if r.canonical_len == 0 {
            problems.push(format!("{} empty canonical string", r.id));
        }
    }
    if problems.is_empty() {
        Ok(Cd3RigGoldenManifest {
            schema_version: CD3_RIG_GOLDEN_SCHEMA,
            producer_version: CD3_RIG_PRODUCER_VERSION,
            git_commit: git_commit.to_string(),
            environment: environment.to_string(),
            records,
        })
    } else {
        Err(problems)
    }
}

pub fn validate_cd3_rig_manifest(
    manifest: &Cd3RigGoldenManifest,
    counting_provenance: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    if manifest.schema_version > CD3_RIG_GOLDEN_SCHEMA {
        problems.push(format!(
            "schema {} newer than supported {}",
            manifest.schema_version, CD3_RIG_GOLDEN_SCHEMA
        ));
    }
    if manifest.records.is_empty() {
        problems.push("manifest has no records".to_string());
    }
    if manifest.git_commit.trim().is_empty() {
        problems.push("empty git_commit provenance".to_string());
    } else if counting_provenance && !is_hex_commit(&manifest.git_commit) {
        problems.push(format!(
            "git_commit {:?} is not a hex SHA; not counting provenance",
            manifest.git_commit
        ));
    }
    if manifest.environment.trim().is_empty() {
        problems.push("empty environment label".to_string());
    }
    let mut seen: Vec<&str> = Vec::new();
    for r in &manifest.records {
        if seen.contains(&r.id.as_str()) {
            problems.push(format!("duplicate producer id {}", r.id));
        }
        seen.push(r.id.as_str());
    }
    problems
}

/// Serialize in the shared cd-golden-manifest text format with
/// a trailing integrity hash over all preceding bytes.
pub fn cd3_rig_manifest_to_text(manifest: &Cd3RigGoldenManifest) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# cd-golden-manifest schema={} producer={} commit={} env={}\n",
        manifest.schema_version,
        manifest.producer_version,
        manifest.git_commit,
        manifest.environment
    ));
    let mut records = manifest.records.clone();
    records.sort_by(|a, b| a.id.cmp(&b.id));
    for r in &records {
        out.push_str(&format!(
            "{} {} {:016x} {} {}\n",
            r.ws,
            r.id,
            r.hash,
            r.canonical_len,
            if r.table_only { 1 } else { 0 }
        ));
    }
    let hash = cd2_rig_fnv(&out);
    out.push_str(&format!("# manifest-hash {:016x}\n", hash));
    out
}

fn header_field<'a>(header: &'a str, key: &str) -> Option<&'a str> {
    let start = header.find(&format!("{key}="))? + key.len() + 1;
    let rest = &header[start..];
    if key == "env" {
        Some(rest.trim())
    } else {
        Some(rest.split_whitespace().next().unwrap_or(""))
    }
}

/// Parse schema-1 text, or legacy schema-0 (`ws id hash`)
/// migrated with canonical_len 0 / producer 1. Truncation,
/// integrity-hash mismatch and unknown schema are rejected.
pub fn parse_cd3_rig_manifest(
    text: &str,
) -> Result<Cd3RigGoldenManifest, Vec<String>> {
    let mut problems = Vec::new();
    let mut lines: Vec<&str> = text.lines().collect();
    let header = match lines.first() {
        Some(h) if h.starts_with("# cd-golden-manifest ") => *h,
        _ => return Err(vec!["missing cd-golden-manifest header".to_string()]),
    };
    lines.remove(0);
    let schema: u32 = header_field(header, "schema")
        .and_then(|v| v.parse().ok())
        .unwrap_or(u32::MAX);
    if schema > CD3_RIG_GOLDEN_SCHEMA {
        return Err(vec![format!("unsupported manifest schema {schema}")]);
    }
    let producer_version: u32 = if schema == 0 {
        1
    } else {
        header_field(header, "producer")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    };
    let git_commit = header_field(header, "commit").unwrap_or("").to_string();
    let environment = header_field(header, "env").unwrap_or("").to_string();
    if schema == CD3_RIG_GOLDEN_SCHEMA {
        match lines.last() {
            Some(last) if last.starts_with("# manifest-hash ") => {
                let stated = last
                    .trim_start_matches("# manifest-hash ")
                    .trim()
                    .to_string();
                let body_len = text.rfind("# manifest-hash ").unwrap_or(text.len());
                let computed = format!("{:016x}", cd2_rig_fnv(&text[..body_len]));
                if stated != computed {
                    problems.push(format!(
                        "manifest-hash mismatch: stated {stated}, computed {computed}"
                    ));
                }
                lines.pop();
            }
            _ => problems.push("missing manifest-hash line (truncated?)".to_string()),
        }
    }
    let mut records = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let expected = if schema == 0 { 3 } else { 5 };
        if fields.len() != expected
            || fields[2].len() != 16
            || !fields[2].chars().all(|c| c.is_ascii_hexdigit())
        {
            problems.push(format!("malformed record line: {line:?}"));
            continue;
        }
        let hash = u64::from_str_radix(fields[2], 16).unwrap_or(0);
        let (canonical_len, table_only) = if schema == 0 {
            (0, false)
        } else {
            (fields[3].parse::<usize>().unwrap_or(0), fields[4] == "1")
        };
        records.push(Cd3RigGoldenRecord {
            ws: fields[0].to_string(),
            id: fields[1].to_string(),
            hash,
            canonical_len,
            table_only,
        });
    }
    let manifest = Cd3RigGoldenManifest {
        schema_version: schema,
        producer_version,
        git_commit,
        environment,
        records,
    };
    problems.extend(validate_cd3_rig_manifest(&manifest, false));
    if problems.is_empty() {
        Ok(manifest)
    } else {
        Err(problems)
    }
}

/// Judge fresh rig rows against a recorded manifest:
/// order-insensitive, Drift names changed/missing/extra ids.
pub fn judge_cd3_rig_manifest(
    recorded: &Cd3RigGoldenManifest,
    produced: &[Cd2RigGoldenRow],
) -> Cd3RigGoldenVerdict {
    let problems = validate_cd3_rig_manifest(recorded, false);
    if !problems.is_empty() {
        return Cd3RigGoldenVerdict::Invalid(problems);
    }
    let recorded_by_id: BTreeMap<&str, &Cd3RigGoldenRecord> = recorded
        .records
        .iter()
        .map(|r| (r.id.as_str(), r))
        .collect();
    let mut changed = Vec::new();
    let mut extra = Vec::new();
    let mut produced_ids: Vec<&str> = Vec::new();
    for row in produced {
        produced_ids.push(row.id);
        match recorded_by_id.get(row.id) {
            None => extra.push(row.id.to_string()),
            Some(rec) => {
                let len_differs =
                    rec.canonical_len != 0 && rec.canonical_len != row.canonical.len();
                if rec.hash != row.hash || rec.ws != row.ws || len_differs {
                    changed.push(row.id.to_string());
                }
            }
        }
    }
    let missing: Vec<String> = recorded
        .records
        .iter()
        .filter(|r| !produced_ids.contains(&r.id.as_str()))
        .map(|r| r.id.clone())
        .collect();
    if changed.is_empty() && missing.is_empty() && extra.is_empty() {
        Cd3RigGoldenVerdict::Match
    } else {
        Cd3RigGoldenVerdict::Drift {
            changed,
            missing,
            extra,
        }
    }
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state >> 33
}

/// Deterministic property sweep (D24), seeded and bounded:
/// round-trip Match, order insensitivity, every single-hash
/// flip Drifts naming its producer, truncation/hand-edit never
/// parse, duplicates Invalid, legacy schema-0 migrates to Match.
pub fn cd3_rig_golden_property_sweep(rows: &[Cd2RigGoldenRow]) -> Vec<String> {
    let mut problems = Vec::new();
    let manifest =
        match record_cd3_rig_manifest(rows, "0123456789abcdef", CD3_RIG_CI_ENVIRONMENT) {
            Ok(m) => m,
            Err(e) => return e,
        };
    let text = cd3_rig_manifest_to_text(&manifest);
    match parse_cd3_rig_manifest(&text) {
        Ok(parsed) => {
            if parsed != manifest {
                problems.push("round-trip changed the manifest".to_string());
            }
            if judge_cd3_rig_manifest(&parsed, rows) != Cd3RigGoldenVerdict::Match {
                problems.push("round-tripped manifest does not judge Match".to_string());
            }
        }
        Err(e) => problems.extend(e),
    }
    let mut shuffled = manifest.clone();
    let mut state = 42u64;
    for i in (1..shuffled.records.len()).rev() {
        let j = (lcg(&mut state) as usize) % (i + 1);
        shuffled.records.swap(i, j);
    }
    if judge_cd3_rig_manifest(&shuffled, rows) != Cd3RigGoldenVerdict::Match {
        problems.push("record order changed the verdict".to_string());
    }
    for (index, record) in manifest.records.iter().enumerate() {
        let mut flipped = manifest.clone();
        flipped.records[index].hash ^= 1u64 << (lcg(&mut state) % 64);
        match judge_cd3_rig_manifest(&flipped, rows) {
            Cd3RigGoldenVerdict::Drift { changed, .. }
                if changed == vec![record.id.clone()] => {}
            other => problems.push(format!(
                "flipping {} judged {other:?}, expected Drift naming it",
                record.id
            )),
        }
    }
    if parse_cd3_rig_manifest(&text[..text.len() / 2]).is_ok() {
        problems.push("truncated manifest parsed".to_string());
    }
    let edited = text.replacen("0123456789abcdef", "fedcba9876543210", 1);
    if parse_cd3_rig_manifest(&edited).is_ok() {
        problems.push("hand-edited manifest parsed despite integrity hash".to_string());
    }
    let mut duplicated = manifest.clone();
    if let Some(first) = manifest.records.first().cloned() {
        duplicated.records.push(first);
    }
    if !matches!(
        judge_cd3_rig_manifest(&duplicated, rows),
        Cd3RigGoldenVerdict::Invalid(_)
    ) {
        problems.push("duplicated record did not judge Invalid".to_string());
    }
    let mut legacy =
        String::from("# cd-golden-manifest schema=0 commit=0123456789abcdef env=legacy-ci\n");
    for r in &manifest.records {
        legacy.push_str(&format!("{} {} {:016x}\n", r.ws, r.id, r.hash));
    }
    match parse_cd3_rig_manifest(&legacy) {
        Ok(migrated) => {
            if judge_cd3_rig_manifest(&migrated, rows) != Cd3RigGoldenVerdict::Match {
                problems.push("migrated legacy manifest does not judge Match".to_string());
            }
        }
        Err(e) => problems.extend(e),
    }
    problems
}

// ---- Executable tutorials (D27) + integration (D22) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd3RigTutorial {
    pub ws: &'static str,
    pub id: String,
    pub title: String,
    pub producer_id: &'static str,
    pub steps: Vec<String>,
}

fn rig_title(ws: &str) -> &'static str {
    match ws {
        "D05" => "IK and constraints",
        "D08" => "Lip-sync and visemes",
        "D09" => "Locomotion",
        "D10" => "State machines",
        "D11" => "Timeline and clips",
        "D12" => "Curve editor",
        "D13" => "Procedural animation",
        "D14" => "Crowds",
        "D19" => "Animation compression and export",
        _ => "unknown workstream",
    }
}

pub fn cd3_rig_tutorials() -> Vec<Cd3RigTutorial> {
    produce_cd2_rig_golden()
        .iter()
        .map(|row| {
            let title = rig_title(row.ws);
            Cd3RigTutorial {
                ws: row.ws,
                id: format!("{}-tutorial", row.id),
                title: format!("{title}: produce and verify a golden row"),
                producer_id: row.id,
                steps: vec![
                    format!(
                        "build the seeded fixture input for {} ({title}) exactly as the producer does",
                        row.ws
                    ),
                    format!("run producer {} on that fixture", row.id),
                    "format the canonical row at fixed precision and hash it (FNV-1a)"
                        .to_string(),
                    "record the hash in a schema-1 manifest with commit + environment"
                        .to_string(),
                    "re-run the producer and judge the manifest: expect Match, \
                     then flip one hash bit and expect Drift naming the producer"
                        .to_string(),
                ],
            }
        })
        .collect()
}

/// Execute one tutorial end to end; returns its canonical row.
pub fn run_cd3_rig_tutorial(ws: &str) -> Result<String, String> {
    let rows = produce_cd2_rig_golden();
    let row = rows
        .iter()
        .find(|r| r.ws == ws)
        .ok_or_else(|| format!("no rig tutorial for {ws}"))?;
    let manifest = record_cd3_rig_manifest(
        std::slice::from_ref(row),
        "0123456789abcdef",
        CD3_RIG_CI_ENVIRONMENT,
    )
    .map_err(|e| e.join("; "))?;
    let parsed = parse_cd3_rig_manifest(&cd3_rig_manifest_to_text(&manifest))
        .map_err(|e| e.join("; "))?;
    if judge_cd3_rig_manifest(&parsed, std::slice::from_ref(row))
        != Cd3RigGoldenVerdict::Match
    {
        return Err(format!("{ws} tutorial manifest did not judge Match"));
    }
    Ok(row.canonical.clone())
}

/// Integration report: produce 9 rows, record, serialize,
/// parse, judge. Agent-readable proof-artifact text.
pub fn cd3_rig_integration_report(
    git_commit: &str,
) -> Result<Vec<String>, Vec<String>> {
    let rows = produce_cd2_rig_golden();
    let manifest = record_cd3_rig_manifest(&rows, git_commit, CD3_RIG_CI_ENVIRONMENT)?;
    let text = cd3_rig_manifest_to_text(&manifest);
    let parsed = parse_cd3_rig_manifest(&text)?;
    let verdict = judge_cd3_rig_manifest(&parsed, &rows);
    Ok(vec![
        format!(
            "cd3-rig-golden records={} schema={} producer={}",
            manifest.records.len(),
            manifest.schema_version,
            manifest.producer_version
        ),
        format!("cd3-rig-golden commit={git_commit} env={CD3_RIG_CI_ENVIRONMENT}"),
        format!("cd3-rig-golden manifest-hash={:016x}", cd2_rig_fnv(&text)),
        format!("cd3-rig-golden verdict={verdict:?}"),
    ])
}

// ---- D14 measured crowd bench (software-labelled) ----

/// Caller/CI identity for the crowd bench mirror. Same honesty
/// rules as rm-render `Cd3BenchIdentity`: placeholders are
/// never provenance-ready, hardware adapter names are rejected
/// for a CPU workload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cd3RigBenchIdentity {
    pub adapter: String,
    pub os: String,
    pub cpu: String,
    pub driver: String,
    pub git_commit: String,
    pub peak_rss_mib: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cd3RigBenchInput {
    pub case_id: &'static str,
    pub adapter: String,
    pub os: String,
    pub cpu: String,
    pub driver: String,
    pub git_commit: String,
    pub warmup: usize,
    pub frame_ms: Vec<f64>,
    pub peak_rss_mib: u64,
    pub frame_hashes: Vec<String>,
    pub sample_kind: &'static str,
    /// Always the software label; this generator cannot produce
    /// hardware evidence.
    pub environment_label: &'static str,
}

pub const CD3_RIG_BENCH_LABEL: &str =
    "llvmpipe/software Vulkan - not GPU performance";
/// Phase E budget for d14-crowd-agents (CD_PERF_CASES mirror).
pub const CD3_D14_P95_BUDGET_MS: f64 = 16.7;
pub const CD3_D14_RSS_CAP_MIB: u64 = 2048;

fn adapter_is_software(adapter: &str) -> bool {
    let lower = adapter.to_ascii_lowercase();
    ["llvmpipe", "lavapipe", "swiftshader", "software", "cpu"]
        .iter()
        .any(|marker| lower.contains(marker))
}

/// Generate measured per-frame samples timing the deterministic
/// crowd workload (generate_crowd 1024 seeded agents +
/// crowd_budget) iteration by iteration, output hash recorded
/// per sample. Fresh crowd per sample; warmup included at the
/// head and discarded by the judge.
pub fn generate_cd3_d14_bench_input(
    identity: &Cd3RigBenchIdentity,
    warmup: usize,
    measured: usize,
) -> Result<Cd3RigBenchInput, Vec<String>> {
    let mut problems = Vec::new();
    if measured < 30 {
        problems.push(format!("measured {measured} < 30; judge needs >= 30"));
    }
    if warmup > 20 {
        problems.push(format!("warmup {warmup} > 20; bounded runs only"));
    }
    if warmup + measured > 500 {
        problems.push("warmup + measured > 500; bounded runs only".to_string());
    }
    for (field, value) in [
        ("adapter", &identity.adapter),
        ("os", &identity.os),
        ("cpu", &identity.cpu),
        ("driver", &identity.driver),
        ("git_commit", &identity.git_commit),
    ] {
        if value.trim().is_empty() {
            problems.push(format!("empty identity {field}"));
        }
    }
    if !adapter_is_software(&identity.adapter) {
        problems.push(format!(
            "adapter {:?} does not classify as software; CPU workloads \
             must be labelled software",
            identity.adapter
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let spec = crate::pack_crowd::CrowdSpec {
        count: 1024,
        clip_count: 3,
        variant_count: 4,
        area_min: [-20.0, 0.0, -20.0],
        area_max: [20.0, 0.0, 20.0],
        seed: 42,
    };
    let total = warmup + measured;
    let mut frame_ms = Vec::with_capacity(total);
    let mut frame_hashes = Vec::with_capacity(total);
    for _ in 0..total {
        let start = Instant::now();
        let agents = crate::pack_crowd::generate_crowd(&spec);
        let budget = crate::pack_crowd::crowd_budget(
            &agents,
            [0.0, 0.0, 0.0],
            &crate::pack_crowd::LodDistances::default(),
            20,
        );
        let first = agents.first().map_or([0.0; 3], |a| a.position);
        let hash = std::hint::black_box(cd2_rig_fnv(&format!(
            "agents={} full={} reduced={} baked={} culled={} bone_evals={} first={:.3},{:.3},{:.3}",
            agents.len(),
            budget.full,
            budget.reduced,
            budget.baked,
            budget.culled,
            budget.estimated_bone_evals,
            first[0],
            first[1],
            first[2]
        )));
        frame_ms.push(start.elapsed().as_secs_f64() * 1000.0);
        frame_hashes.push(format!("{hash:016x}"));
    }
    Ok(Cd3RigBenchInput {
        case_id: "d14-crowd-agents",
        adapter: identity.adapter.clone(),
        os: identity.os.clone(),
        cpu: identity.cpu.clone(),
        driver: identity.driver.clone(),
        git_commit: identity.git_commit.clone(),
        warmup,
        frame_ms,
        peak_rss_mib: identity.peak_rss_mib,
        frame_hashes,
        sample_kind: "per-frame",
        environment_label: CD3_RIG_BENCH_LABEL,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cd3RigBenchVerdict {
    Pass,
    Fail,
    InsufficientSamples,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cd3RigBenchReport {
    pub verdict: Cd3RigBenchVerdict,
    pub samples_used: usize,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub provenance_ready: bool,
    pub provenance_problems: Vec<String>,
    pub report_lines: Vec<String>,
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    let idx = ((sorted.len() as f64) * q).ceil() as usize;
    sorted[idx.saturating_sub(1).min(sorted.len() - 1)]
}

/// Judge generated crowd samples against the Phase E budget
/// (p95, RSS cap, hash stability -- all gated on software
/// evidence for this non-hardware case). D14's D12 cell was
/// already counted as a Phase B cost model; a Pass here is
/// strengthening measured evidence, not a new cell.
pub fn judge_cd3_d14_bench(input: &Cd3RigBenchInput) -> Cd3RigBenchReport {
    let usable: Vec<f64> = input
        .frame_ms
        .iter()
        .skip(input.warmup)
        .copied()
        .filter(|t| t.is_finite() && *t >= 0.0)
        .collect();
    let mut provenance_problems = Vec::new();
    if !is_hex_commit(&input.git_commit) {
        provenance_problems
            .push(format!("git_commit {:?} is not a hex SHA", input.git_commit));
    }
    if input.cpu.trim().is_empty() || input.cpu == "unknown-cpu" {
        provenance_problems.push("cpu identity unknown".to_string());
    }
    if input.peak_rss_mib == 0 {
        provenance_problems
            .push("peak RSS unknown (0); measure it, never assume".to_string());
    }
    let hash_stable = !input.frame_hashes.is_empty()
        && input
            .frame_hashes
            .iter()
            .all(|h| h == &input.frame_hashes[0]);
    if !hash_stable {
        provenance_problems
            .push("workload output hash unstable across samples".to_string());
    }
    if usable.len() < 30 {
        provenance_problems.push(format!("{} measured samples < 30", usable.len()));
        return Cd3RigBenchReport {
            verdict: Cd3RigBenchVerdict::InsufficientSamples,
            samples_used: usable.len(),
            p50_ms: None,
            p95_ms: None,
            provenance_ready: false,
            report_lines: vec![format!(
                "cd3-bench case=d14-crowd-agents verdict=InsufficientSamples \
                 samples_used={} environment={}",
                usable.len(),
                input.environment_label
            )],
            provenance_problems,
        };
    }
    let mut sorted = usable.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = percentile(&sorted, 0.50);
    let p95 = percentile(&sorted, 0.95);
    let mut verdict = Cd3RigBenchVerdict::Pass;
    let mut reasons = Vec::new();
    if p95 > CD3_D14_P95_BUDGET_MS {
        verdict = Cd3RigBenchVerdict::Fail;
        reasons.push(format!("p95 {p95:.2} ms over budget {CD3_D14_P95_BUDGET_MS}"));
    }
    if input.peak_rss_mib > CD3_D14_RSS_CAP_MIB {
        verdict = Cd3RigBenchVerdict::Fail;
        reasons.push(format!(
            "RSS {} MiB over cap {}",
            input.peak_rss_mib, CD3_D14_RSS_CAP_MIB
        ));
    }
    if !hash_stable {
        verdict = Cd3RigBenchVerdict::Fail;
        reasons.push("output hash unstable across run".to_string());
    }
    let provenance_ready = provenance_problems.is_empty();
    let mut report_lines = vec![
        format!(
            "cd3-bench case=d14-crowd-agents ws=D14 verdict={verdict:?} \
             samples_used={} warmup={}",
            usable.len(),
            input.warmup
        ),
        format!(
            "cd3-bench p50_ms={p50:.3} p95_ms={p95:.3} peak_rss_mib={}",
            input.peak_rss_mib
        ),
        format!(
            "cd3-bench adapter={} cpu={} os={} driver={} commit={}",
            input.adapter, input.cpu, input.os, input.driver, input.git_commit
        ),
        format!("cd3-bench environment={}", input.environment_label),
        format!(
            "cd3-bench provenance_ready={provenance_ready} \
             d12=strengthening-only (Phase B cost-model cell already counted)"
        ),
    ];
    for reason in reasons {
        report_lines.push(format!("cd3-bench reason: {reason}"));
    }
    for problem in &provenance_problems {
        report_lines.push(format!("cd3-bench provenance: {problem}"));
    }
    Cd3RigBenchReport {
        verdict,
        samples_used: usable.len(),
        p50_ms: Some(p50),
        p95_ms: Some(p95),
        provenance_ready,
        provenance_problems,
        report_lines,
    }
}

// ---- Claim accounting (rig side) ----

/// New dimensions claimed after CI for one rig-side workstream:
/// D15/D20/D22/D24/D27/D49, minus D13 D24 (Phase B prior).
/// D14 D12 is strengthening evidence only, never re-claimed.
pub fn cd3_rig_claim_dims(ws: &str) -> Vec<u32> {
    if !CD2_RIG_PRODUCER_WS.contains(&ws) {
        return Vec::new();
    }
    let mut dims = vec![15, 20, 22, 24, 27, 49];
    if ws == "D13" {
        dims.retain(|d| *d != 24);
    }
    dims.sort_unstable();
    dims
}

/// Rig-side claimed total: 9x6 - 1 = 53.
pub fn cd3_rig_claim_total() -> usize {
    CD2_RIG_PRODUCER_WS
        .iter()
        .map(|ws| cd3_rig_claim_dims(ws).len())
        .sum()
}

pub fn validate_cd3_rig_claims() -> Vec<String> {
    let mut problems = Vec::new();
    if cd3_rig_claim_total() != 53 {
        problems.push(format!(
            "rig claim total {} != 53",
            cd3_rig_claim_total()
        ));
    }
    for ws in CD2_RIG_PRODUCER_WS {
        for dim in cd3_rig_claim_dims(ws) {
            if [1, 2, 3, 9, 10, 26].contains(&dim) {
                problems.push(format!("{ws} re-claims Phase E D{dim}"));
            }
            if [12, 23, 25].contains(&dim) {
                problems.push(format!("{ws} re-claims Phase F/B D{dim}"));
            }
        }
    }
    problems
}

/// CI design for the rig side (integrator executes).
pub const CD3_RIG_CI_STEPS: &[&str] = &[
    "declare evidence3_cd_rig in rm-animation lib.rs",
    "existing cargo test --workspace --locked executes the 9 producers, manifest record/parse/judge, property sweeps, tutorials and D14 measured sample generation; no workflow edit needed for the test leg",
    "recording leg: archive cd3_rig_integration_report (GITHUB_SHA commit) + manifest text with the render-side manifest; record the 9 hashes in the Phase G ledger (40 total with rm-render)",
    "counting leg for D14: generate warmup=5 measured=60 with CI identity (RM_BENCH_CPU, GITHUB_SHA, measured RSS), judge, archive report_lines; Pass is strengthening evidence for the already-counted D12 cell, reported either way",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_records_9_rows_and_judges_match() {
        let rows = produce_cd2_rig_golden();
        assert_eq!(rows.len(), 9);
        let manifest =
            record_cd3_rig_manifest(&rows, "0123456789abcdef", CD3_RIG_CI_ENVIRONMENT)
                .expect("record");
        assert_eq!(manifest.records.len(), 9);
        assert_eq!(
            validate_cd3_rig_manifest(&manifest, true),
            Vec::<String>::new()
        );
        assert_eq!(
            judge_cd3_rig_manifest(&manifest, &rows),
            Cd3RigGoldenVerdict::Match
        );
        let placeholder =
            record_cd3_rig_manifest(&rows, "ci-test", CD3_RIG_CI_ENVIRONMENT)
                .expect("record");
        assert!(!validate_cd3_rig_manifest(&placeholder, true).is_empty());
    }

    #[test]
    fn property_sweep_and_tutorials_hold() {
        let rows = produce_cd2_rig_golden();
        assert_eq!(cd3_rig_golden_property_sweep(&rows), Vec::<String>::new());
        let tutorials = cd3_rig_tutorials();
        assert_eq!(tutorials.len(), 9);
        for tutorial in &tutorials {
            assert!(tutorial.steps.len() >= 3, "{}", tutorial.id);
            assert!(!run_cd3_rig_tutorial(tutorial.ws)
                .expect("tutorial runs")
                .is_empty());
        }
        assert!(run_cd3_rig_tutorial("C01").is_err());
    }

    #[test]
    fn d14_bench_generates_measured_software_samples() {
        let identity = Cd3RigBenchIdentity {
            adapter: "llvmpipe".to_string(),
            os: std::env::consts::OS.to_string(),
            cpu: "ci-test-runner".to_string(),
            driver: "software".to_string(),
            git_commit: "0123456789abcdef".to_string(),
            peak_rss_mib: 512,
        };
        let input = generate_cd3_d14_bench_input(&identity, 2, 30).expect("generate");
        assert_eq!(input.frame_ms.len(), 32);
        assert!(input.frame_hashes.iter().all(|h| h == &input.frame_hashes[0]));
        assert!(input.environment_label.contains("not GPU performance"));
        let report = judge_cd3_d14_bench(&input);
        assert_eq!(report.samples_used, 30);
        assert!(report.provenance_ready, "{:?}", report.provenance_problems);
        // Verdict not asserted Pass: runner load must not flake.
        let mut hardware = identity.clone();
        hardware.adapter = "AMD Radeon Vega 7".to_string();
        assert!(generate_cd3_d14_bench_input(&hardware, 2, 30).is_err());
        assert!(generate_cd3_d14_bench_input(&identity, 2, 10).is_err());
    }

    #[test]
    fn integration_report_and_claims() {
        let report = cd3_rig_integration_report("0123456789abcdef").expect("report");
        assert!(report.iter().any(|l| l.contains("records=9")));
        assert!(report.iter().any(|l| l.contains("verdict=Match")));
        assert_eq!(validate_cd3_rig_claims(), Vec::<String>::new());
        assert_eq!(cd3_rig_claim_total(), 53);
        assert!(!cd3_rig_claim_dims("D13").contains(&24));
        assert!(!cd3_rig_claim_dims("D14").contains(&12));
    }
}
