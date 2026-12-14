//! Domain G encoding-side concrete logic for the
//! workstreams this crate owns: G01 asset ingestion, G02
//! DCC interchange, G03 project format, G15 encoding /
//! finishing, G16 audio + subtitles, G17 delivery /
//! publishing, G18 compliance / licensing — plus the
//! encoding-relevant WS17 performance judges (encode
//! budget, parallel-chunk speedup model, preview cache
//! warming, binary-size gate).
//!
//! The dimension engines (`write_g_surfaces`,
//! `write_g_proof`, `write_g_harden`) cover the remaining
//! D-cells for these workstreams; this module carries the
//! domain law they judge with: streaming hash verification,
//! quarantine, derivative plans, DCC loss budgets, format
//! header round-trip + migration steps + reference cycles,
//! rendition-ladder verification, chunk concatenation,
//! two-pass plans, loudness/subtitle/stem/sync QA, delivery
//! package verification, publish gates, archival retention
//! and license/credits/privacy audit trails.
//!
//! Pure logic over caller-supplied facts. Existing
//! executors stay authoritative (`finishing.rs` encode,
//! rm-audio loudness, rm-compositor subtitles); nothing
//! here encodes, decodes, uploads or publishes. Platform
//! limits are planning constants to re-verify, license
//! logic is bookkeeping not legal advice. Not wired into
//! `lib.rs` yet.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishError {
    Invalid(String),
    Blocked(Vec<String>),
}

impl FinishError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "finish.invalid",
            Self::Blocked(_) => "finish.blocked",
        }
    }
}

pub type FinishResult<T> = Result<T, FinishError>;

fn invalid(message: impl Into<String>) -> FinishError {
    FinishError::Invalid(message.into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ------------------------------------------------------ G01 ingestion

/// Streaming SHA-256 verification: feed chunks in order,
/// finish compares against the expected digest. A
/// truncated or reordered stream never verifies.
#[derive(Debug, Clone)]
pub struct StreamingHash {
    hasher: Sha256,
    pub bytes: u64,
    pub chunks: u64,
}

impl StreamingHash {
    pub fn new() -> Self {
        Self {
            hasher: Sha256::new(),
            bytes: 0,
            chunks: 0,
        }
    }

    pub fn update(&mut self, chunk: &[u8]) {
        self.hasher.update(chunk);
        self.bytes += chunk.len() as u64;
        self.chunks += 1;
    }

    pub fn finish_hex(self) -> String {
        self.hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    pub fn verify(self, expected_hex: &str) -> FinishResult<u64> {
        let bytes = self.bytes;
        let actual = self.finish_hex();
        if actual == expected_hex {
            Ok(bytes)
        } else {
            Err(FinishError::Blocked(vec![format!(
                "asset hash mismatch: {actual} != {expected_hex}"
            )]))
        }
    }
}

impl Default for StreamingHash {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuarantineReason {
    HashMismatch,
    UnknownFormat,
    Oversize,
    MissingLicense,
}

/// Quarantine judge: any reason quarantines the asset;
/// release requires every reason cleared plus approval.
pub fn quarantine_judge(
    hash_ok: bool,
    format_known: bool,
    bytes: u64,
    max_bytes: u64,
    license_known: bool,
) -> Vec<QuarantineReason> {
    let mut reasons = Vec::new();
    if !hash_ok {
        reasons.push(QuarantineReason::HashMismatch);
    }
    if !format_known {
        reasons.push(QuarantineReason::UnknownFormat);
    }
    if bytes > max_bytes {
        reasons.push(QuarantineReason::Oversize);
    }
    if !license_known {
        reasons.push(QuarantineReason::MissingLicense);
    }
    reasons
}

pub fn quarantine_release(reasons: &[QuarantineReason], approved: bool) -> FinishResult<()> {
    if !reasons.is_empty() {
        return Err(FinishError::Blocked(vec![format!(
            "quarantine reasons remain: {reasons:?}"
        )]));
    }
    if !approved {
        return Err(FinishError::Blocked(vec![
            "quarantine-release approval required".to_string(),
        ]));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivativePlan {
    pub kind: &'static str, // proxy | thumbnail | waveform | mipchain
    pub scale_percent: u32,
    pub estimated_bytes: u64,
}

/// Derivative plan for an ingested asset; estimates are
/// labelled planning numbers, not measurements.
pub fn derivative_plan(source_bytes: u64) -> Vec<DerivativePlan> {
    vec![
        DerivativePlan {
            kind: "proxy",
            scale_percent: 25,
            estimated_bytes: source_bytes / 16,
        },
        DerivativePlan {
            kind: "thumbnail",
            scale_percent: 5,
            estimated_bytes: source_bytes / 400,
        },
        DerivativePlan {
            kind: "waveform",
            scale_percent: 1,
            estimated_bytes: source_bytes / 10_000,
        },
    ]
}

// ------------------------------------------------------ G02 DCC exchange

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DccCapabilities {
    pub format: &'static str,
    pub importable: bool,
    pub exportable: bool,
    pub preserves: Vec<&'static str>,
    pub drops: Vec<&'static str>,
}

pub fn dcc_capabilities(format: &str) -> FinishResult<DccCapabilities> {
    match format {
        "gltf" | "glb" => Ok(DccCapabilities {
            format: "gltf",
            importable: true,
            exportable: true,
            preserves: vec!["nodes", "meshes", "materials", "skins", "animations"],
            drops: vec!["texture-bytes-by-name"],
        }),
        "usda" => Ok(DccCapabilities {
            format: "usda",
            importable: true,
            exportable: true,
            preserves: vec!["nodes", "meshes", "materials"],
            drops: vec!["skins", "animations"],
        }),
        "obj" => Ok(DccCapabilities {
            format: "obj",
            importable: true,
            exportable: true,
            preserves: vec!["meshes"],
            drops: vec!["materials", "skins", "animations", "nodes"],
        }),
        "fbx" | "alembic" | "blend" | "usdz" => Ok(DccCapabilities {
            format: "typed-unsupported",
            importable: false,
            exportable: false,
            preserves: Vec::new(),
            drops: vec!["everything"],
        }),
        other => Err(invalid(format!("unknown DCC format {other}"))),
    }
}

/// Round-trip loss judge: dropped feature count must stay
/// within the loss budget, and typed-unsupported formats
/// refuse outright.
pub fn dcc_roundtrip_judge(format: &str, loss_budget: usize) -> FinishResult<Vec<&'static str>> {
    let caps = dcc_capabilities(format)?;
    if !caps.importable {
        return Err(FinishError::Blocked(vec![format!(
            "{format} is typed-unsupported; no silent lossy import"
        )]));
    }
    if caps.drops.len() > loss_budget {
        return Err(FinishError::Blocked(vec![format!(
            "{format} drops {:?}, over loss budget {loss_budget}",
            caps.drops
        )]));
    }
    Ok(caps.drops)
}

// ------------------------------------------------------ G03 project format

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatHeader {
    pub magic: &'static str,
    pub version: u32,
    pub scenes: u32,
    pub assets: u32,
}

impl FormatHeader {
    pub fn serialize(&self) -> String {
        format!(
            "{} v{} scenes={} assets={}",
            self.magic, self.version, self.scenes, self.assets
        )
    }

    pub fn parse(text: &str) -> FinishResult<Self> {
        let parts: Vec<&str> = text.split_whitespace().collect();
        if parts.len() != 4 || parts[0] != "rustmotion-project" {
            return Err(invalid(format!("bad format header {text:?}")));
        }
        let version = parts[1]
            .strip_prefix('v')
            .and_then(|v| v.parse::<u32>().ok())
            .ok_or_else(|| invalid("bad format version"))?;
        let field = |part: &str, name: &str| -> FinishResult<u32> {
            part.strip_prefix(name)
                .and_then(|v| v.parse::<u32>().ok())
                .ok_or_else(|| invalid(format!("bad header field {part}")))
        };
        Ok(Self {
            magic: "rustmotion-project",
            version,
            scenes: field(parts[2], "scenes=")?,
            assets: field(parts[3], "assets=")?,
        })
    }
}

/// Stepwise migration execution plan; multi-scene
/// downgrade is refused, single-scene downgrade is the
/// one lossless case.
pub fn format_migration_steps(from: u32, to: u32, scenes: u32) -> FinishResult<Vec<String>> {
    if from == to {
        return Err(invalid(format!("already at format v{to}")));
    }
    if to < from {
        if scenes > 1 {
            return Err(FinishError::Blocked(vec![
                "multi-scene downgrade refused".to_string()
            ]));
        }
        return Ok(vec![format!("downgrade single-scene v{from} -> v{to}")]);
    }
    Ok((from..to)
        .map(|v| format!("migrate format v{v} -> v{}", v + 1))
        .collect())
}

/// Reference graph validation: unknown references and
/// cycles are named.
pub fn reference_graph_check(refs: &BTreeMap<String, Vec<String>>) -> FinishResult<()> {
    for (node, targets) in refs {
        for target in targets {
            if !refs.contains_key(target) {
                return Err(invalid(format!("{node} references unknown {target}")));
            }
        }
    }
    // Cycle check by repeated leaf removal.
    let mut remaining: Vec<String> = refs.keys().cloned().collect();
    loop {
        let leaves: Vec<String> = remaining
            .iter()
            .filter(|node| refs[*node].iter().all(|target| !remaining.contains(target)))
            .cloned()
            .collect();
        if leaves.is_empty() {
            break;
        }
        remaining.retain(|node| !leaves.contains(node));
    }
    if remaining.is_empty() {
        Ok(())
    } else {
        Err(FinishError::Blocked(vec![format!(
            "reference cycle among {remaining:?}"
        )]))
    }
}

// ------------------------------------------------------ G15 finishing

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendition {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub bitrate_kbps: u32,
    pub keyframe_interval_s: u32,
    pub color: &'static str, // bt709 | bt2020-pq | srgb
}

/// Rendition ladder verification: strictly descending
/// resolution and bitrate, sane keyframe interval, known
/// color metadata. HDR metadata over SDR frames must be
/// labelled by the caller, never implied here.
pub fn verify_ladder(ladder: &[Rendition]) -> FinishResult<()> {
    if ladder.is_empty() {
        return Err(invalid("rendition ladder is empty"));
    }
    for rendition in ladder {
        if rendition.width == 0 || rendition.height == 0 || rendition.bitrate_kbps == 0 {
            return Err(invalid(format!(
                "rendition {} has zero dimension/bitrate",
                rendition.name
            )));
        }
        if !(1..=10).contains(&rendition.keyframe_interval_s) {
            return Err(invalid(format!(
                "rendition {} keyframe interval out of range",
                rendition.name
            )));
        }
        if !["bt709", "bt2020-pq", "srgb"].contains(&rendition.color) {
            return Err(invalid(format!(
                "rendition {} unknown color {}",
                rendition.name, rendition.color
            )));
        }
    }
    for pair in ladder.windows(2) {
        let (hi, lo) = (&pair[0], &pair[1]);
        if lo.width >= hi.width || lo.bitrate_kbps >= hi.bitrate_kbps {
            return Err(invalid(format!(
                "ladder not strictly descending at {} -> {}",
                hi.name, lo.name
            )));
        }
    }
    Ok(())
}

/// Chunk concatenation plan: chunks must tile the frame
/// range exactly, in order, with matching codec params.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeChunk {
    pub index: u32,
    pub start_frame: u64,
    pub end_frame: u64,
    pub params_digest: String,
    pub verified: bool,
}

pub fn concat_plan(chunks: &[EncodeChunk], total_frames: u64) -> FinishResult<Vec<u32>> {
    let mut cursor = 0u64;
    let mut order = Vec::new();
    let mut params: Option<&str> = None;
    for (i, chunk) in chunks.iter().enumerate() {
        if chunk.index != i as u32 || chunk.start_frame != cursor {
            return Err(invalid(format!("chunk gap/overlap at index {i}")));
        }
        if !chunk.verified {
            return Err(FinishError::Blocked(vec![format!(
                "chunk {} not verified; concat refused",
                chunk.index
            )]));
        }
        match params {
            None => params = Some(&chunk.params_digest),
            Some(expected) if expected != chunk.params_digest => {
                return Err(FinishError::Blocked(vec![format!(
                    "chunk {} params differ; concat refused",
                    chunk.index
                )]));
            }
            _ => {}
        }
        cursor = chunk.end_frame;
        order.push(chunk.index);
    }
    if cursor != total_frames {
        return Err(invalid(format!(
            "chunks cover {cursor} of {total_frames} frames"
        )));
    }
    Ok(order)
}

/// Two-pass encode plan: analysis pass must precede the
/// encode pass and share the same params digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoPassPlan {
    pub analysis_params: String,
    pub encode_params: String,
    pub target_bitrate_kbps: u32,
}

impl TwoPassPlan {
    pub fn validate(&self) -> FinishResult<()> {
        if self.analysis_params != self.encode_params {
            return Err(invalid("two-pass params must match between passes"));
        }
        if self.target_bitrate_kbps == 0 {
            return Err(invalid("two-pass target bitrate must be positive"));
        }
        Ok(())
    }
}

// ------------------------------------------------------ G16 audio/subtitles

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoudnessReport {
    /// Integrated loudness in milli-LUFS (e.g. -14000).
    pub integrated_milli_lufs: i64,
    /// True peak in milli-dBTP (e.g. -1000 = -1 dBTP).
    pub true_peak_milli_dbtp: i64,
}

/// Loudness QA against a platform target: integrated
/// within tolerance, true peak under the ceiling.
pub fn loudness_judge(
    report: &LoudnessReport,
    target_milli_lufs: i64,
    tolerance_milli: i64,
    peak_ceiling_milli_dbtp: i64,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if (report.integrated_milli_lufs - target_milli_lufs).abs() > tolerance_milli {
        blockers.push(format!(
            "loudness {} milli-LUFS off target {}",
            report.integrated_milli_lufs, target_milli_lufs
        ));
    }
    if report.true_peak_milli_dbtp > peak_ceiling_milli_dbtp {
        blockers.push(format!(
            "true peak {} milli-dBTP over ceiling {}",
            report.true_peak_milli_dbtp, peak_ceiling_milli_dbtp
        ));
    }
    blockers
}

/// Normalize decision: gain needed to hit the target,
/// refused when it would push true peak over the ceiling.
pub fn normalize_gain_milli_db(
    report: &LoudnessReport,
    target_milli_lufs: i64,
    peak_ceiling_milli_dbtp: i64,
) -> FinishResult<i64> {
    let gain = target_milli_lufs - report.integrated_milli_lufs;
    if report.true_peak_milli_dbtp + gain > peak_ceiling_milli_dbtp {
        return Err(FinishError::Blocked(vec![
            "normalize gain would exceed true-peak ceiling; use limiting".to_string(),
        ]));
    }
    Ok(gain)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Visible character count discounting common combining
/// marks (incl. Bengali virama/vowel signs). Not full
/// grapheme segmentation; labelled as such.
pub fn visible_chars(text: &str) -> usize {
    text.chars()
        .filter(|c| {
            let code = *c as u32;
            !matches!(code, 0x0300..=0x036F | 0x09BE..=0x09C4 | 0x09CD | 0x09D7 | 0x200C | 0x200D)
        })
        .count()
}

/// Subtitle cue QA: duration, reading speed (CPS), gap to
/// the next cue and overlap.
pub fn subtitle_qa(cues: &[SubtitleCue], max_cps: u64, min_gap_ms: u64) -> Vec<String> {
    let mut blockers = Vec::new();
    for (i, cue) in cues.iter().enumerate() {
        if cue.end_ms <= cue.start_ms {
            blockers.push(format!("cue {i} has non-positive duration"));
            continue;
        }
        let duration_ms = cue.end_ms - cue.start_ms;
        let cps = visible_chars(&cue.text) as u64 * 1000 / duration_ms;
        if cps > max_cps {
            blockers.push(format!("cue {i} reading speed {cps} cps over {max_cps}"));
        }
        if let Some(next) = cues.get(i + 1) {
            if next.start_ms < cue.end_ms {
                blockers.push(format!("cue {i} overlaps cue {}", i + 1));
            } else if next.start_ms - cue.end_ms < min_gap_ms {
                blockers.push(format!("cue {i} gap under {min_gap_ms}ms"));
            }
        }
    }
    blockers
}

/// Stem completeness: dialogue/music/effects present.
pub fn stem_completeness(stems: &[&str]) -> Vec<&'static str> {
    ["dialogue", "music", "effects"]
        .iter()
        .filter(|stem| !stems.contains(stem))
        .copied()
        .collect()
}

/// A/V sync judge: offset within one frame at the given
/// fps (milli-ms precision via integer math).
pub fn sync_ok(offset_ms: i64, fps: u32) -> bool {
    if fps == 0 {
        return false;
    }
    offset_ms.abs() * i64::from(fps) <= 1000
}

// ------------------------------------------------------ G17 delivery

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryFile {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryPackage {
    pub platform: &'static str,
    pub files: Vec<DeliveryFile>,
    pub manifest_sha256: String,
}

pub fn delivery_manifest_hash(files: &[DeliveryFile]) -> String {
    let mut lines: Vec<String> = files
        .iter()
        .map(|f| format!("{}|{}|{}", f.name, f.bytes, f.sha256))
        .collect();
    lines.sort();
    sha256_hex(lines.join("\n").as_bytes())
}

/// Package verification: manifest hash matches, names are
/// safe (no traversal), no empty files.
pub fn verify_delivery_package(package: &DeliveryPackage) -> FinishResult<()> {
    if package.files.is_empty() {
        return Err(invalid("delivery package is empty"));
    }
    for file in &package.files {
        if file.name.contains("..") || file.name.starts_with('/') || file.bytes == 0 {
            return Err(invalid(format!(
                "unsafe or empty delivery file {}",
                file.name
            )));
        }
    }
    let actual = delivery_manifest_hash(&package.files);
    if actual != package.manifest_sha256 {
        return Err(FinishError::Blocked(vec![format!(
            "delivery manifest hash mismatch: {actual}"
        )]));
    }
    Ok(())
}

/// Publish gate: package verified + QA passed + compliance
/// passed + approval recorded. Any missing leg blocks.
pub fn publish_gate(
    package_verified: bool,
    qa_passed: bool,
    compliance_passed: bool,
    approved: bool,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if !package_verified {
        blockers.push("package not verified");
    }
    if !qa_passed {
        blockers.push("qa not passed");
    }
    if !compliance_passed {
        blockers.push("compliance not passed");
    }
    if !approved {
        blockers.push("publish approval missing");
    }
    blockers
}

/// Archival retention judge: keep until the retention
/// date; legal hold always keeps.
pub fn archival_keep(today_day: u64, retain_until_day: u64, legal_hold: bool) -> bool {
    legal_hold || today_day < retain_until_day
}

// ------------------------------------------------------ G18 compliance

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicenseKind {
    Owned,
    Cc0,
    CcBy,
    CcByNc,
    Commercial,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseRecord {
    pub asset: String,
    pub kind: LicenseKind,
    pub attribution: Option<String>,
    pub commercial_use: bool,
}

/// Rights check for distribution. Unknown licenses block
/// by design; NC licenses block commercial distribution;
/// CC-BY requires attribution. Bookkeeping, not legal
/// advice.
pub fn check_rights(record: &LicenseRecord, commercial_distribution: bool) -> Vec<String> {
    let mut blockers = Vec::new();
    match record.kind {
        LicenseKind::Unknown => {
            blockers.push(format!(
                "{}: unknown license blocks distribution",
                record.asset
            ));
        }
        LicenseKind::CcByNc if commercial_distribution => {
            blockers.push(format!(
                "{}: non-commercial license blocks commercial distribution",
                record.asset
            ));
        }
        LicenseKind::CcBy | LicenseKind::CcByNc
            if record
                .attribution
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty() =>
        {
            blockers.push(format!("{}: attribution required", record.asset));
        }
        _ => {}
    }
    if commercial_distribution && !record.commercial_use && record.kind != LicenseKind::Owned {
        // Only add when not already blocked for the same reason.
        if blockers.is_empty() {
            blockers.push(format!("{}: commercial use not granted", record.asset));
        }
    }
    blockers
}

/// Credits block: one line per attributed asset, sorted.
pub fn credits_block(records: &[LicenseRecord]) -> Vec<String> {
    let mut lines: Vec<String> = records
        .iter()
        .filter_map(|r| {
            r.attribution
                .as_ref()
                .map(|attribution| format!("{} — {}", r.asset, attribution))
        })
        .collect();
    lines.sort();
    lines
}

/// Privacy checklist gate for a delivery.
pub fn privacy_blockers(
    personal_data_present: bool,
    consent_recorded: bool,
    retention_set: bool,
    deletion_path: bool,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if personal_data_present && !consent_recorded {
        blockers.push("personal data without recorded consent");
    }
    if !retention_set {
        blockers.push("retention period not set");
    }
    if !deletion_path {
        blockers.push("deletion path missing");
    }
    blockers
}

/// Compliance audit trail: hash-chained audit entries so
/// the audit itself is tamper-evident.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComplianceAudit {
    pub entries: Vec<(String, String)>, // entry, hash
}

impl ComplianceAudit {
    pub fn record(&mut self, entry: &str) -> String {
        let prev = self
            .entries
            .last()
            .map(|(_, hash)| hash.as_str())
            .unwrap_or("genesis");
        let hash = sha256_hex(format!("{prev}|{entry}").as_bytes());
        self.entries.push((entry.to_string(), hash.clone()));
        hash
    }

    pub fn verify(&self) -> bool {
        let mut prev = "genesis".to_string();
        for (entry, hash) in &self.entries {
            if sha256_hex(format!("{prev}|{entry}").as_bytes()) != *hash {
                return false;
            }
            prev = hash.clone();
        }
        true
    }
}

// ------------------------------------------- WS17 encoding performance

/// Encode budget judge over caller-measured chunk times;
/// synthetic samples cannot support a performance claim
/// (RM-1850), so provenance is explicit.
pub fn encode_budget_judge(
    chunk_times_ms: &[u64],
    budget_ms_per_chunk: u64,
    measured: bool,
) -> FinishResult<bool> {
    if !measured {
        return Err(FinishError::Blocked(vec![
            "encode times not measured; no performance claim".to_string(),
        ]));
    }
    if chunk_times_ms.is_empty() {
        return Err(invalid("no encode chunk samples"));
    }
    let mut sorted = chunk_times_ms.to_vec();
    sorted.sort_unstable();
    let p95 = sorted[(95 * (sorted.len() - 1)) / 100];
    Ok(p95 <= budget_ms_per_chunk)
}

/// Parallel chunk speedup model (Amdahl): serial fraction
/// in milli (100 = 10% serial). A model, labelled as such.
pub fn parallel_speedup_milli(serial_milli: u64, workers: u32) -> u64 {
    if workers == 0 {
        return 0;
    }
    let serial = serial_milli.min(1000);
    let parallel = 1000 - serial;
    // speedup = 1 / (serial + parallel/workers), in milli.
    let denominator_milli = serial + parallel / u64::from(workers);
    if denominator_milli == 0 {
        return 0;
    }
    1_000_000 / denominator_milli
}

/// Preview cache warming within a byte budget, most
/// recent first.
pub fn preview_warming_plan(recent: &[(String, u64)], byte_budget: u64) -> Vec<String> {
    let mut plan = Vec::new();
    let mut spent = 0u64;
    for (key, bytes) in recent {
        if spent.saturating_add(*bytes) <= byte_budget {
            spent += bytes;
            plan.push(key.clone());
        }
    }
    plan
}

/// Binary-size gate: growth over the threshold (milli-
/// percent) needs review.
pub fn binary_size_gate(before_bytes: u64, after_bytes: u64, threshold_milli_pct: i64) -> bool {
    if before_bytes == 0 {
        return false;
    }
    let delta = ((after_bytes as i64 - before_bytes as i64) * 100_000) / before_bytes as i64;
    delta <= threshold_milli_pct
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g01_streaming_hash_quarantine_derivatives() {
        let mut hash = StreamingHash::new();
        hash.update(b"hello ");
        hash.update(b"world");
        let expected = sha256_hex(b"hello world");
        assert_eq!(hash.verify(&expected).unwrap(), 11);
        let mut truncated = StreamingHash::new();
        truncated.update(b"hello");
        assert!(truncated.verify(&expected).is_err());

        assert!(quarantine_judge(true, true, 10, 100, true).is_empty());
        assert_eq!(quarantine_judge(false, false, 200, 100, false).len(), 4);
        assert!(quarantine_release(&[], true).is_ok());
        assert!(quarantine_release(&[], false).is_err());
        assert!(quarantine_release(&[QuarantineReason::Oversize], true).is_err());

        let plan = derivative_plan(1_600_000);
        assert_eq!(plan.len(), 3);
        assert!(plan
            .windows(2)
            .all(|w| w[0].estimated_bytes >= w[1].estimated_bytes));
    }

    #[test]
    fn g02_dcc_capabilities_and_loss_budget() {
        assert!(dcc_capabilities("glb").unwrap().importable);
        assert_eq!(dcc_roundtrip_judge("gltf", 1).unwrap().len(), 1);
        assert!(dcc_roundtrip_judge("obj", 1).is_err());
        assert!(dcc_roundtrip_judge("fbx", 99).is_err());
        assert!(dcc_capabilities("nope").is_err());
    }

    #[test]
    fn g03_header_migration_reference_graph() {
        let header = FormatHeader {
            magic: "rustmotion-project",
            version: 4,
            scenes: 3,
            assets: 12,
        };
        assert_eq!(FormatHeader::parse(&header.serialize()).unwrap(), header);
        assert!(FormatHeader::parse("nope").is_err());

        assert_eq!(format_migration_steps(1, 4, 3).unwrap().len(), 3);
        assert!(format_migration_steps(4, 3, 3).is_err());
        assert_eq!(format_migration_steps(4, 3, 1).unwrap().len(), 1);

        let mut refs = BTreeMap::new();
        refs.insert("scene".to_string(), vec!["fox".to_string()]);
        refs.insert("fox".to_string(), vec!["texture".to_string()]);
        refs.insert("texture".to_string(), Vec::new());
        reference_graph_check(&refs).unwrap();
        refs.insert("texture".to_string(), vec!["scene".to_string()]);
        assert!(reference_graph_check(&refs).is_err());
        let mut unknown = BTreeMap::new();
        unknown.insert("scene".to_string(), vec!["ghost".to_string()]);
        assert!(reference_graph_check(&unknown).is_err());
    }

    #[test]
    fn g15_ladder_concat_two_pass() {
        let ladder = vec![
            Rendition {
                name: "1080p".into(),
                width: 1920,
                height: 1080,
                bitrate_kbps: 8000,
                keyframe_interval_s: 2,
                color: "bt709",
            },
            Rendition {
                name: "720p".into(),
                width: 1280,
                height: 720,
                bitrate_kbps: 4000,
                keyframe_interval_s: 2,
                color: "bt709",
            },
        ];
        verify_ladder(&ladder).unwrap();
        let mut inverted = ladder.clone();
        inverted.reverse();
        assert!(verify_ladder(&inverted).is_err());
        assert!(verify_ladder(&[]).is_err());

        let chunks = vec![
            EncodeChunk {
                index: 0,
                start_frame: 0,
                end_frame: 60,
                params_digest: "p".into(),
                verified: true,
            },
            EncodeChunk {
                index: 1,
                start_frame: 60,
                end_frame: 120,
                params_digest: "p".into(),
                verified: true,
            },
        ];
        assert_eq!(concat_plan(&chunks, 120).unwrap(), vec![0, 1]);
        assert!(concat_plan(&chunks, 119).is_err());
        let mut unverified = chunks.clone();
        unverified[1].verified = false;
        assert!(concat_plan(&unverified, 120).is_err());

        TwoPassPlan {
            analysis_params: "p".into(),
            encode_params: "p".into(),
            target_bitrate_kbps: 8000,
        }
        .validate()
        .unwrap();
        assert!(TwoPassPlan {
            analysis_params: "p".into(),
            encode_params: "q".into(),
            target_bitrate_kbps: 8000,
        }
        .validate()
        .is_err());
    }

    #[test]
    fn g16_loudness_subtitles_stems_sync() {
        let report = LoudnessReport {
            integrated_milli_lufs: -14_000,
            true_peak_milli_dbtp: -1_500,
        };
        assert!(loudness_judge(&report, -14_000, 500, -1_000).is_empty());
        assert_eq!(loudness_judge(&report, -23_000, 500, -1_000).len(), 1);
        assert_eq!(
            normalize_gain_milli_db(&report, -14_000, -1_000).unwrap(),
            0
        );
        let quiet = LoudnessReport {
            integrated_milli_lufs: -20_000,
            true_peak_milli_dbtp: -500,
        };
        assert!(normalize_gain_milli_db(&quiet, -14_000, -1_000).is_err());

        // Bangla conjunct: combining marks discounted.
        assert!(visible_chars("স্কুলে") < "স্কুলে".chars().count());
        let cues = vec![
            SubtitleCue {
                start_ms: 0,
                end_ms: 2000,
                text: "Hello friend".into(),
            },
            SubtitleCue {
                start_ms: 2100,
                end_ms: 4000,
                text: "আমি স্কুলে যাচ্ছি".into(),
            },
        ];
        assert!(subtitle_qa(&cues, 20, 80).is_empty());
        let overlapping = vec![
            SubtitleCue {
                start_ms: 0,
                end_ms: 2000,
                text: "a".into(),
            },
            SubtitleCue {
                start_ms: 1000,
                end_ms: 3000,
                text: "b".into(),
            },
        ];
        assert!(!subtitle_qa(&overlapping, 20, 80).is_empty());

        assert_eq!(stem_completeness(&["dialogue", "music"]), vec!["effects"]);
        assert!(sync_ok(20, 30));
        assert!(!sync_ok(100, 30));
    }

    #[test]
    fn g17_package_publish_archival() {
        let files = vec![
            DeliveryFile {
                name: "video.mp4".into(),
                bytes: 1000,
                sha256: sha256_hex(b"video"),
            },
            DeliveryFile {
                name: "captions.srt".into(),
                bytes: 100,
                sha256: sha256_hex(b"captions"),
            },
        ];
        let package = DeliveryPackage {
            platform: "youtube",
            manifest_sha256: delivery_manifest_hash(&files),
            files,
        };
        verify_delivery_package(&package).unwrap();
        let mut tampered = package.clone();
        tampered.files[0].bytes = 999;
        assert!(verify_delivery_package(&tampered).is_err());

        assert!(publish_gate(true, true, true, true).is_empty());
        assert_eq!(publish_gate(true, false, true, false).len(), 2);
        assert!(archival_keep(10, 100, false));
        assert!(!archival_keep(100, 100, false));
        assert!(archival_keep(100, 100, true));
    }

    #[test]
    fn g18_rights_credits_privacy_audit() {
        let unknown = LicenseRecord {
            asset: "font.ttf".into(),
            kind: LicenseKind::Unknown,
            attribution: None,
            commercial_use: false,
        };
        assert!(!check_rights(&unknown, false).is_empty());
        let cc_by = LicenseRecord {
            asset: "music.wav".into(),
            kind: LicenseKind::CcBy,
            attribution: Some("Artist".into()),
            commercial_use: true,
        };
        assert!(check_rights(&cc_by, true).is_empty());
        let cc_by_nc = LicenseRecord {
            kind: LicenseKind::CcByNc,
            ..cc_by.clone()
        };
        assert!(!check_rights(&cc_by_nc, true).is_empty());
        assert!(check_rights(&cc_by_nc, false).is_empty());
        assert_eq!(credits_block(&[cc_by]).len(), 1);

        assert!(privacy_blockers(true, true, true, true).is_empty());
        assert_eq!(privacy_blockers(true, false, false, false).len(), 3);

        let mut audit = ComplianceAudit::default();
        audit.record("audit started");
        audit.record("rights checked");
        assert!(audit.verify());
        audit.entries[0].0 = "tampered".to_string();
        assert!(!audit.verify());
    }

    #[test]
    fn ws17_encoding_perf_judges() {
        assert!(encode_budget_judge(&[100, 110, 105], 200, true).unwrap());
        assert!(!encode_budget_judge(&[500, 510, 520], 200, true).unwrap());
        assert!(encode_budget_judge(&[100], 200, false).is_err());

        // 10% serial, 4 workers: 1/(0.1+0.9/4)=3.076x.
        assert_eq!(parallel_speedup_milli(100, 4), 3076);
        assert_eq!(parallel_speedup_milli(1000, 4), 1000);
        assert_eq!(parallel_speedup_milli(0, 4), 4000);

        let recent = vec![("a".to_string(), 100u64), ("b".to_string(), 100)];
        assert_eq!(preview_warming_plan(&recent, 150), vec!["a".to_string()]);
        assert!(binary_size_gate(1000, 1050, 10_000));
        assert!(!binary_size_gate(1000, 1200, 10_000));
    }
}
