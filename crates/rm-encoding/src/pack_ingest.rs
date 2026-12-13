//! Plan 3 domain G01/G02/G03 — asset ingestion, DCC interchange,
//! and project-format models (RM-8001..8150).
//!
//! Pure logic only: identity/hash validation, staged import,
//! deduplication, relink scoring, quarantine, derivative plans,
//! DCC capability/loss reporting, round-trip verdicts, and
//! versioned project-format migration planning. No file, network,
//! or process I/O; callers supply observed facts (hashes, sizes,
//! probe results) and this module decides. Not wired into
//! `lib.rs` yet — Phase B integration (see
//! `docs/mega/production-cells.md`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- errors

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IngestError {
    EmptyName,
    InvalidHash(String),
    ZeroSize,
    DuplicateId(String),
    UnknownAsset(String),
    IllegalTransition { from: String, to: String },
    UnsupportedFormat(String),
    VersionTooNew { found: u32, supported: u32 },
    DanglingReference(String),
    CycleDetected(String),
}

impl IngestError {
    /// Stable machine-readable code (dimension D10).
    pub fn code(&self) -> &'static str {
        match self {
            IngestError::EmptyName => "ingest.empty_name",
            IngestError::InvalidHash(_) => "ingest.invalid_hash",
            IngestError::ZeroSize => "ingest.zero_size",
            IngestError::DuplicateId(_) => "ingest.duplicate_id",
            IngestError::UnknownAsset(_) => "ingest.unknown_asset",
            IngestError::IllegalTransition { .. } => "ingest.illegal_transition",
            IngestError::UnsupportedFormat(_) => "ingest.unsupported_format",
            IngestError::VersionTooNew { .. } => "format.version_too_new",
            IngestError::DanglingReference(_) => "format.dangling_reference",
            IngestError::CycleDetected(_) => "format.cycle_detected",
        }
    }
    /// Whether retrying the same input could ever succeed.
    pub fn retryable(&self) -> bool {
        false
    }
    pub fn hint(&self) -> &'static str {
        match self {
            IngestError::InvalidHash(_) => "supply a lowercase hex SHA-256 digest",
            IngestError::VersionTooNew { .. } => "upgrade RustMotion or export an older format",
            IngestError::DanglingReference(_) => "relink or remove the missing reference",
            _ => "fix the input and re-run preflight",
        }
    }
}

// ---------------------------------------------------------------- G01 assets

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AssetKind {
    Mesh,
    Texture,
    Audio,
    Font,
    Video,
    Script,
    Rig,
    Other,
}

impl AssetKind {
    pub fn from_extension(ext: &str) -> AssetKind {
        match ext.to_ascii_lowercase().as_str() {
            "glb" | "gltf" | "obj" | "stl" | "ply" | "usd" | "usda" | "fbx" => AssetKind::Mesh,
            "png" | "jpg" | "jpeg" | "exr" | "hdr" | "ktx2" | "webp" => AssetKind::Texture,
            "wav" | "mp3" | "ogg" | "flac" | "aac" => AssetKind::Audio,
            "ttf" | "otf" | "woff2" => AssetKind::Font,
            "mp4" | "mov" | "webm" | "mkv" => AssetKind::Video,
            "rms" | "lua" | "py" | "js" => AssetKind::Script,
            "rig" => AssetKind::Rig,
            _ => AssetKind::Other,
        }
    }
}

/// A content-addressed asset identity. The hash is the identity;
/// the name is only a label (D03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRef {
    pub id: String,
    pub name: String,
    pub kind: AssetKind,
    pub sha256: String,
    pub size_bytes: u64,
}

pub fn is_valid_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl AssetRef {
    pub fn new(
        id: &str,
        name: &str,
        kind: AssetKind,
        sha256: &str,
        size_bytes: u64,
    ) -> Result<AssetRef, IngestError> {
        if id.trim().is_empty() || name.trim().is_empty() {
            return Err(IngestError::EmptyName);
        }
        if !is_valid_sha256(sha256) {
            return Err(IngestError::InvalidHash(sha256.to_string()));
        }
        if size_bytes == 0 {
            return Err(IngestError::ZeroSize);
        }
        Ok(AssetRef {
            id: id.to_string(),
            name: name.to_string(),
            kind,
            sha256: sha256.to_string(),
            size_bytes,
        })
    }
    /// Short content address for logs/manifests: first 12 hex chars.
    pub fn short_hash(&self) -> &str {
        &self.sha256[..12]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportStage {
    Staged,
    Probed,
    Validated,
    Accepted,
    Quarantined,
    Rejected,
}

impl ImportStage {
    pub fn name(&self) -> &'static str {
        match self {
            ImportStage::Staged => "staged",
            ImportStage::Probed => "probed",
            ImportStage::Validated => "validated",
            ImportStage::Accepted => "accepted",
            ImportStage::Quarantined => "quarantined",
            ImportStage::Rejected => "rejected",
        }
    }
    pub fn can_transition_to(&self, to: ImportStage) -> bool {
        use ImportStage::*;
        matches!(
            (self, to),
            (Staged, Probed)
                | (Staged, Quarantined)
                | (Staged, Rejected)
                | (Probed, Validated)
                | (Probed, Quarantined)
                | (Probed, Rejected)
                | (Validated, Accepted)
                | (Validated, Quarantined)
                | (Validated, Rejected)
                | (Quarantined, Staged)
                | (Quarantined, Rejected)
        )
    }
    pub fn is_terminal(&self) -> bool {
        matches!(self, ImportStage::Accepted | ImportStage::Rejected)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportRecord {
    pub asset: AssetRef,
    pub stage: ImportStage,
    pub findings: Vec<String>,
    /// Monotonic caller-supplied tick of last transition (audit, D15).
    pub updated_tick: u64,
}

impl ImportRecord {
    pub fn new(asset: AssetRef, tick: u64) -> ImportRecord {
        ImportRecord {
            asset,
            stage: ImportStage::Staged,
            findings: Vec::new(),
            updated_tick: tick,
        }
    }
    pub fn transition(&mut self, to: ImportStage, tick: u64) -> Result<(), IngestError> {
        if !self.stage.can_transition_to(to) {
            return Err(IngestError::IllegalTransition {
                from: self.stage.name().to_string(),
                to: to.name().to_string(),
            });
        }
        self.stage = to;
        self.updated_tick = tick;
        Ok(())
    }
}

/// Probe facts a caller observed about a staged file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeFacts {
    pub decodable: bool,
    pub has_alpha: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_ms: Option<u64>,
    pub embedded_license: Option<String>,
}

/// Validation outcome: hard errors reject, warnings quarantine only
/// when policy says so; otherwise they ride along as findings (D09).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationReport {
    pub fn verdict(&self, quarantine_on_warning: bool) -> ImportStage {
        if !self.errors.is_empty() {
            ImportStage::Rejected
        } else if quarantine_on_warning && !self.warnings.is_empty() {
            ImportStage::Quarantined
        } else {
            ImportStage::Validated
        }
    }
}

pub fn validate_asset(asset: &AssetRef, probe: &ProbeFacts, max_bytes: u64) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    if !probe.decodable {
        errors.push("asset is not decodable".to_string());
    }
    if asset.size_bytes > max_bytes {
        errors.push(format!(
            "asset size {} exceeds limit {}",
            asset.size_bytes, max_bytes
        ));
    }
    match asset.kind {
        AssetKind::Texture | AssetKind::Video => match (probe.width, probe.height) {
            (Some(w), Some(h)) => {
                if w == 0 || h == 0 {
                    errors.push("zero dimension".to_string());
                }
                if asset.kind == AssetKind::Texture
                    && (!w.is_power_of_two() || !h.is_power_of_two())
                {
                    warnings.push("texture is not power-of-two".to_string());
                }
            }
            _ => warnings.push("dimensions unknown".to_string()),
        },
        AssetKind::Audio if probe.duration_ms == Some(0) => {
            errors.push("audio has zero duration".to_string());
        }
        _ => {}
    }
    if probe.embedded_license.is_none() {
        warnings.push("no embedded license metadata".to_string());
    }
    ValidationReport { errors, warnings }
}

/// Deduplication index keyed by content hash (D11/D33): identical
/// bytes are stored once no matter how many names reference them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DedupeIndex {
    by_hash: BTreeMap<String, Vec<String>>,
}

impl DedupeIndex {
    pub fn new() -> DedupeIndex {
        DedupeIndex::default()
    }
    /// Returns true when this hash was already present (a duplicate).
    pub fn insert(&mut self, asset: &AssetRef) -> bool {
        let ids = self.by_hash.entry(asset.sha256.clone()).or_default();
        let dup = !ids.is_empty();
        if !ids.contains(&asset.id) {
            ids.push(asset.id.clone());
            ids.sort();
        }
        dup
    }
    pub fn canonical_id(&self, sha256: &str) -> Option<&str> {
        self.by_hash
            .get(sha256)
            .and_then(|v| v.first())
            .map(|s| s.as_str())
    }
    pub fn unique_contents(&self) -> usize {
        self.by_hash.len()
    }
    pub fn total_references(&self) -> usize {
        self.by_hash.values().map(|v| v.len()).sum()
    }
    /// Bytes saved versus storing every reference, given sizes by id.
    pub fn saved_bytes(&self, sizes: &BTreeMap<String, u64>) -> u64 {
        let mut saved = 0u64;
        for ids in self.by_hash.values() {
            for extra in ids.iter().skip(1) {
                saved = saved.saturating_add(sizes.get(extra).copied().unwrap_or(0));
            }
        }
        saved
    }
}

/// Candidate file found on disk while relinking a missing asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelinkCandidate {
    pub path: String,
    pub name: String,
    pub sha256: Option<String>,
    pub size_bytes: u64,
}

/// Score 0..=100. Exact hash match is conclusive (100); otherwise
/// name and size similarity only ever suggest, never prove.
pub fn relink_score(missing: &AssetRef, cand: &RelinkCandidate) -> u32 {
    if let Some(h) = &cand.sha256 {
        if *h == missing.sha256 {
            return 100;
        }
    }
    let mut score = 0u32;
    if cand.name.eq_ignore_ascii_case(&missing.name) {
        score += 50;
    } else if stem(&cand.name).eq_ignore_ascii_case(stem(&missing.name)) {
        score += 30;
    }
    if cand.size_bytes == missing.size_bytes {
        score += 40;
    } else if missing.size_bytes > 0 {
        let diff = cand.size_bytes.abs_diff(missing.size_bytes) as f64;
        let ratio = diff / missing.size_bytes as f64;
        if ratio < 0.05 {
            score += 20;
        } else if ratio < 0.25 {
            score += 10;
        }
    }
    score.min(99)
}

fn stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// Best candidate at or above `threshold`; ties break by path so the
/// result is deterministic (D11).
pub fn best_relink<'a>(
    missing: &AssetRef,
    candidates: &'a [RelinkCandidate],
    threshold: u32,
) -> Option<(&'a RelinkCandidate, u32)> {
    let mut best: Option<(&RelinkCandidate, u32)> = None;
    for cand in candidates {
        let score = relink_score(missing, cand);
        if score < threshold {
            continue;
        }
        let better = match best {
            None => true,
            Some((b, bs)) => score > bs || (score == bs && cand.path < b.path),
        };
        if better {
            best = Some((cand, score));
        }
    }
    best
}

/// Derivative (proxy/thumbnail/mip) plan with a bounded budget (D13).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DerivativeSpec {
    pub label: String,
    pub max_dimension: u32,
    pub estimated_bytes: u64,
}

pub fn derivative_plan(kind: AssetKind, width: u32, height: u32) -> Vec<DerivativeSpec> {
    let mut out = Vec::new();
    if kind != AssetKind::Texture && kind != AssetKind::Video {
        return out;
    }
    let longest = width.max(height);
    for (label, cap) in [
        ("proxy-1024", 1024u32),
        ("thumb-256", 256),
        ("thumb-64", 64),
    ] {
        if longest > cap {
            // Rough RGBA estimate scaled by area ratio; a planning
            // number, never a promise about encoded size.
            let scale = cap as f64 / longest as f64;
            let est = (width as f64 * scale) * (height as f64 * scale) * 4.0;
            out.push(DerivativeSpec {
                label: label.to_string(),
                max_dimension: cap,
                estimated_bytes: est as u64,
            });
        }
    }
    out
}

pub fn derivatives_within_budget(
    plan: &[DerivativeSpec],
    budget_bytes: u64,
) -> Vec<DerivativeSpec> {
    // Keep smallest first when budget is tight: thumbnails are the
    // most useful per byte in browsers/review.
    let mut sorted: Vec<DerivativeSpec> = plan.to_vec();
    sorted.sort_by_key(|d| d.estimated_bytes);
    let mut kept = Vec::new();
    let mut spent = 0u64;
    for d in sorted {
        if spent.saturating_add(d.estimated_bytes) <= budget_bytes {
            spent += d.estimated_bytes;
            kept.push(d);
        }
    }
    kept.sort_by_key(|a| std::cmp::Reverse(a.max_dimension));
    kept
}

// ---------------------------------------------------------------- G02 DCC

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DccFormat {
    Gltf,
    Glb,
    Usd,
    Usda,
    Obj,
    Fbx,
    Alembic,
    Blend,
}

impl DccFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            DccFormat::Gltf => "gltf",
            DccFormat::Glb => "glb",
            DccFormat::Usd => "usd",
            DccFormat::Usda => "usda",
            DccFormat::Obj => "obj",
            DccFormat::Fbx => "fbx",
            DccFormat::Alembic => "abc",
            DccFormat::Blend => "blend",
        }
    }
    pub fn from_extension(ext: &str) -> Option<DccFormat> {
        match ext.to_ascii_lowercase().as_str() {
            "gltf" => Some(DccFormat::Gltf),
            "glb" => Some(DccFormat::Glb),
            "usd" | "usdc" => Some(DccFormat::Usd),
            "usda" => Some(DccFormat::Usda),
            "obj" => Some(DccFormat::Obj),
            "fbx" => Some(DccFormat::Fbx),
            "abc" => Some(DccFormat::Alembic),
            "blend" => Some(DccFormat::Blend),
            _ => None,
        }
    }
}

/// What a format can carry, as far as this pipeline models it.
/// `Unsupported` formats are typed refusals, never silent drops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Support {
    Full,
    Partial,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormatCapabilities {
    pub format: DccFormat,
    pub meshes: Support,
    pub skins: Support,
    pub animation: Support,
    pub morphs: Support,
    pub materials_pbr: Support,
    pub cameras: Support,
    pub lights: Support,
    pub import_support: Support,
    pub export_support: Support,
}

pub fn format_capabilities(format: DccFormat) -> FormatCapabilities {
    use Support::*;
    let (meshes, skins, animation, morphs, materials_pbr, cameras, lights, imp, exp) = match format
    {
        DccFormat::Gltf | DccFormat::Glb => {
            (Full, Full, Full, Full, Full, Full, Partial, Full, Full)
        }
        DccFormat::Usd | DccFormat::Usda => (
            Full, Partial, Partial, Partial, Partial, Full, Partial, Partial, Partial,
        ),
        DccFormat::Obj => (
            Partial,
            Unsupported,
            Unsupported,
            Unsupported,
            Partial,
            Unsupported,
            Unsupported,
            Partial,
            Partial,
        ),
        // Honest typed-unsupported, matching Wave 18 behaviour.
        DccFormat::Fbx | DccFormat::Alembic | DccFormat::Blend => (
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
            Unsupported,
        ),
    };
    FormatCapabilities {
        format,
        meshes,
        skins,
        animation,
        morphs,
        materials_pbr,
        cameras,
        lights,
        import_support: imp,
        export_support: exp,
    }
}

/// Scene features present in a source, for loss reporting (D08).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SceneFeatures {
    pub meshes: u32,
    pub skinned_meshes: u32,
    pub animation_clips: u32,
    pub morph_targets: u32,
    pub pbr_materials: u32,
    pub cameras: u32,
    pub lights: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LossEntry {
    pub feature: String,
    pub count: u32,
    pub support: Support,
    pub note: String,
}

/// Every feature that would be degraded or dropped on export to
/// `format`, in a stable order. Empty means lossless as modelled.
pub fn loss_report(features: &SceneFeatures, format: DccFormat) -> Vec<LossEntry> {
    let caps = format_capabilities(format);
    let rows: [(&str, u32, Support); 7] = [
        ("meshes", features.meshes, caps.meshes),
        ("skinned_meshes", features.skinned_meshes, caps.skins),
        ("animation_clips", features.animation_clips, caps.animation),
        ("morph_targets", features.morph_targets, caps.morphs),
        ("pbr_materials", features.pbr_materials, caps.materials_pbr),
        ("cameras", features.cameras, caps.cameras),
        ("lights", features.lights, caps.lights),
    ];
    let mut out = Vec::new();
    for (feature, count, support) in rows {
        if count == 0 || support == Support::Full {
            continue;
        }
        let note = match support {
            Support::Partial => "preserved partially; verify after round-trip",
            Support::Unsupported => "dropped on export",
            Support::Full => unreachable!(),
        };
        out.push(LossEntry {
            feature: feature.to_string(),
            count,
            support,
            note: note.to_string(),
        });
    }
    out
}

/// Counts observed after a round-trip, compared with the source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundTripVerdict {
    pub equal: bool,
    pub differences: Vec<String>,
}

pub fn round_trip_verdict(source: &SceneFeatures, back: &SceneFeatures) -> RoundTripVerdict {
    let rows: [(&str, u32, u32); 7] = [
        ("meshes", source.meshes, back.meshes),
        ("skinned_meshes", source.skinned_meshes, back.skinned_meshes),
        (
            "animation_clips",
            source.animation_clips,
            back.animation_clips,
        ),
        ("morph_targets", source.morph_targets, back.morph_targets),
        ("pbr_materials", source.pbr_materials, back.pbr_materials),
        ("cameras", source.cameras, back.cameras),
        ("lights", source.lights, back.lights),
    ];
    let mut differences = Vec::new();
    for (name, a, b) in rows {
        if a != b {
            differences.push(format!("{name}: source {a}, round-trip {b}"));
        }
    }
    RoundTripVerdict {
        equal: differences.is_empty(),
        differences,
    }
}

pub fn require_importable(format: DccFormat) -> Result<(), IngestError> {
    if format_capabilities(format).import_support == Support::Unsupported {
        return Err(IngestError::UnsupportedFormat(
            format.extension().to_string(),
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------- G03 format

pub const CURRENT_FORMAT_VERSION: u32 = 4;
pub const OLDEST_READABLE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormatHeader {
    pub version: u32,
    pub project_id: String,
    pub created_tick: u64,
    pub scene_count: u32,
    pub asset_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MigrationStep {
    pub from_version: u32,
    pub to_version: u32,
    pub description: String,
    /// True when the step cannot be undone by an older build.
    pub one_way: bool,
}

/// Ordered migration plan from `found` to current (D20). Newer than
/// supported is a typed refusal; older than readable likewise.
pub fn migration_plan(found: u32) -> Result<Vec<MigrationStep>, IngestError> {
    if found > CURRENT_FORMAT_VERSION {
        return Err(IngestError::VersionTooNew {
            found,
            supported: CURRENT_FORMAT_VERSION,
        });
    }
    if found < OLDEST_READABLE_VERSION {
        return Err(IngestError::VersionTooNew {
            found,
            supported: OLDEST_READABLE_VERSION,
        });
    }
    let descriptions: BTreeMap<u32, (&str, bool)> = [
        (1, ("materialize single scene into scene list", false)),
        (2, ("assign stable UIDs to all entities", false)),
        (3, ("hash assets and record content addresses", true)),
    ]
    .into_iter()
    .collect();
    let mut steps = Vec::new();
    let mut v = found;
    while v < CURRENT_FORMAT_VERSION {
        let (desc, one_way) = descriptions
            .get(&v)
            .copied()
            .unwrap_or(("migrate format", false));
        steps.push(MigrationStep {
            from_version: v,
            to_version: v + 1,
            description: desc.to_string(),
            one_way,
        });
        v += 1;
    }
    Ok(steps)
}

pub fn migration_is_one_way(steps: &[MigrationStep]) -> bool {
    steps.iter().any(|s| s.one_way)
}

/// Reference graph validation: every referenced id exists, and the
/// parent relation is acyclic (D03/D09).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReferenceGraph {
    /// entity id -> ids it references
    pub references: BTreeMap<String, Vec<String>>,
    /// entity id -> parent id
    pub parents: BTreeMap<String, String>,
}

impl ReferenceGraph {
    pub fn validate(&self) -> Result<(), IngestError> {
        for (from, refs) in &self.references {
            if !self.references.contains_key(from) && !self.parents.contains_key(from) {
                // `from` itself is a key of references by construction.
                return Err(IngestError::DanglingReference(from.clone()));
            }
            for r in refs {
                if !self.references.contains_key(r) && !self.parents.contains_key(r) {
                    return Err(IngestError::DanglingReference(r.clone()));
                }
            }
        }
        for start in self.parents.keys() {
            let mut seen: Vec<&str> = Vec::new();
            let mut cur: &str = start.as_str();
            loop {
                if seen.contains(&cur) {
                    return Err(IngestError::CycleDetected(start.clone()));
                }
                seen.push(cur);
                match self.parents.get(cur) {
                    Some(parent) => cur = parent.as_str(),
                    None => break,
                }
            }
        }
        Ok(())
    }
    /// Entities nothing references and that have no parent: roots.
    pub fn roots(&self) -> Vec<String> {
        let mut referenced: Vec<&str> = Vec::new();
        for refs in self.references.values() {
            for r in refs {
                referenced.push(r.as_str());
            }
        }
        let mut roots: Vec<String> = self
            .references
            .keys()
            .filter(|id| !referenced.contains(&id.as_str()) && !self.parents.contains_key(*id))
            .cloned()
            .collect();
        roots.sort();
        roots
    }
}

/// Schema invariant check over a header + counts (D02/D09).
pub fn validate_header(header: &FormatHeader) -> Vec<String> {
    let mut problems = Vec::new();
    if header.project_id.trim().is_empty() {
        problems.push("project_id is empty".to_string());
    }
    if header.version == 0 {
        problems.push("format version is zero".to_string());
    }
    if header.scene_count == 0 {
        problems.push("project has no scenes".to_string());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(c: char) -> String {
        std::iter::repeat_n(c, 64).collect()
    }
    fn asset(id: &str, name: &str, h: char, size: u64) -> AssetRef {
        AssetRef::new(id, name, AssetKind::Texture, &hash(h), size).unwrap()
    }

    #[test]
    fn asset_identity_validation() {
        assert!(is_valid_sha256(&hash('a')));
        assert!(!is_valid_sha256(&hash('A')));
        assert!(!is_valid_sha256("abc"));
        assert_eq!(
            AssetRef::new("x", "n", AssetKind::Mesh, "zz", 10)
                .unwrap_err()
                .code(),
            "ingest.invalid_hash"
        );
        assert_eq!(
            AssetRef::new("x", "n", AssetKind::Mesh, &hash('a'), 0).unwrap_err(),
            IngestError::ZeroSize
        );
        assert_eq!(asset("a1", "fox.png", 'b', 10).short_hash().len(), 12);
        assert_eq!(AssetKind::from_extension("GLB"), AssetKind::Mesh);
        assert_eq!(AssetKind::from_extension("xyz"), AssetKind::Other);
    }

    #[test]
    fn import_stage_machine() {
        let mut rec = ImportRecord::new(asset("a1", "fox.png", 'a', 10), 1);
        assert!(rec.transition(ImportStage::Accepted, 2).is_err());
        rec.transition(ImportStage::Probed, 2).unwrap();
        rec.transition(ImportStage::Quarantined, 3).unwrap();
        rec.transition(ImportStage::Staged, 4).unwrap();
        rec.transition(ImportStage::Probed, 5).unwrap();
        rec.transition(ImportStage::Validated, 6).unwrap();
        rec.transition(ImportStage::Accepted, 7).unwrap();
        assert!(rec.stage.is_terminal());
        assert_eq!(rec.updated_tick, 7);
    }

    #[test]
    fn validation_verdicts() {
        let a = asset("a1", "fox.png", 'a', 10);
        let good = ProbeFacts {
            decodable: true,
            has_alpha: true,
            width: Some(512),
            height: Some(512),
            duration_ms: None,
            embedded_license: Some("CC0".into()),
        };
        let r = validate_asset(&a, &good, 1000);
        assert!(r.errors.is_empty() && r.warnings.is_empty());
        assert_eq!(r.verdict(true), ImportStage::Validated);
        let npot = ProbeFacts {
            width: Some(500),
            ..good.clone()
        };
        let r = validate_asset(&a, &npot, 1000);
        assert_eq!(r.verdict(true), ImportStage::Quarantined);
        assert_eq!(r.verdict(false), ImportStage::Validated);
        let bad = ProbeFacts {
            decodable: false,
            ..good
        };
        assert_eq!(
            validate_asset(&a, &bad, 1000).verdict(false),
            ImportStage::Rejected
        );
        assert_eq!(validate_asset(&a, &bad, 5).errors.len(), 2);
    }

    #[test]
    fn dedupe_counts_and_savings() {
        let mut idx = DedupeIndex::new();
        assert!(!idx.insert(&asset("a1", "fox.png", 'a', 100)));
        assert!(idx.insert(&asset("a2", "fox-copy.png", 'a', 100)));
        assert!(!idx.insert(&asset("a3", "tree.png", 'b', 50)));
        assert_eq!(idx.unique_contents(), 2);
        assert_eq!(idx.total_references(), 3);
        assert_eq!(idx.canonical_id(&hash('a')), Some("a1"));
        let sizes: BTreeMap<String, u64> =
            [("a1".into(), 100), ("a2".into(), 100), ("a3".into(), 50)]
                .into_iter()
                .collect();
        assert_eq!(idx.saved_bytes(&sizes), 100);
    }

    #[test]
    fn relink_scoring_and_best() {
        let missing = asset("a1", "fox.png", 'a', 1000);
        let exact = RelinkCandidate {
            path: "/x/renamed.png".into(),
            name: "renamed.png".into(),
            sha256: Some(hash('a')),
            size_bytes: 5,
        };
        assert_eq!(relink_score(&missing, &exact), 100);
        let similar = RelinkCandidate {
            path: "/y/fox.png".into(),
            name: "fox.png".into(),
            sha256: None,
            size_bytes: 1000,
        };
        assert_eq!(relink_score(&missing, &similar), 90);
        let weak = RelinkCandidate {
            path: "/z/other.png".into(),
            name: "other.png".into(),
            sha256: None,
            size_bytes: 10,
        };
        assert!(best_relink(&missing, std::slice::from_ref(&weak), 50).is_none());
        let candidates = [weak, similar];
        let (best, score) = best_relink(&missing, &candidates, 50).unwrap();
        assert_eq!(best.path, "/y/fox.png");
        assert_eq!(score, 90);
    }

    #[test]
    fn derivative_plan_and_budget() {
        let plan = derivative_plan(AssetKind::Texture, 2048, 1024);
        assert_eq!(plan.len(), 3);
        assert!(derivative_plan(AssetKind::Audio, 0, 0).is_empty());
        assert!(derivative_plan(AssetKind::Texture, 32, 32).is_empty());
        let kept = derivatives_within_budget(&plan, 20_000);
        assert!(kept.iter().all(|d| d.max_dimension <= 256));
        assert_eq!(derivatives_within_budget(&plan, u64::MAX).len(), 3);
    }

    #[test]
    fn dcc_capabilities_and_loss() {
        assert_eq!(DccFormat::from_extension("glb"), Some(DccFormat::Glb));
        assert_eq!(DccFormat::from_extension("nope"), None);
        assert!(require_importable(DccFormat::Glb).is_ok());
        assert_eq!(
            require_importable(DccFormat::Fbx).unwrap_err().code(),
            "ingest.unsupported_format"
        );
        let feats = SceneFeatures {
            meshes: 3,
            skinned_meshes: 1,
            animation_clips: 2,
            morph_targets: 4,
            pbr_materials: 3,
            cameras: 1,
            lights: 2,
        };
        let glb_loss = loss_report(&feats, DccFormat::Glb);
        assert_eq!(glb_loss.len(), 1); // lights partial only
        assert_eq!(glb_loss[0].feature, "lights");
        let obj_loss = loss_report(&feats, DccFormat::Obj);
        assert!(obj_loss
            .iter()
            .any(|l| l.feature == "animation_clips" && l.support == Support::Unsupported));
        assert!(loss_report(&SceneFeatures::default(), DccFormat::Obj).is_empty());
    }

    #[test]
    fn round_trip_verdict_reports_diffs() {
        let src = SceneFeatures {
            meshes: 3,
            cameras: 1,
            ..Default::default()
        };
        assert!(round_trip_verdict(&src, &src.clone()).equal);
        let back = SceneFeatures {
            meshes: 2,
            cameras: 1,
            ..Default::default()
        };
        let v = round_trip_verdict(&src, &back);
        assert!(!v.equal);
        assert_eq!(v.differences, vec!["meshes: source 3, round-trip 2"]);
    }

    #[test]
    fn migration_plans() {
        assert!(migration_plan(CURRENT_FORMAT_VERSION).unwrap().is_empty());
        let steps = migration_plan(1).unwrap();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].from_version, 1);
        assert_eq!(steps[2].to_version, CURRENT_FORMAT_VERSION);
        assert!(migration_is_one_way(&steps));
        assert!(!migration_is_one_way(&migration_plan(2).unwrap()[..1]));
        assert_eq!(
            migration_plan(99).unwrap_err().code(),
            "format.version_too_new"
        );
        assert!(migration_plan(0).is_err());
    }

    #[test]
    fn reference_graph_validation() {
        let mut g = ReferenceGraph::default();
        g.references.insert("scene".into(), vec!["fox".into()]);
        g.references.insert("fox".into(), vec![]);
        g.parents.insert("fox".into(), "scene".into());
        assert!(g.validate().is_ok());
        assert_eq!(g.roots(), vec!["scene"]);
        let mut bad = g.clone();
        bad.references.insert("scene".into(), vec!["ghost".into()]);
        assert_eq!(
            bad.validate().unwrap_err().code(),
            "format.dangling_reference"
        );
        let mut cyc = ReferenceGraph::default();
        cyc.references.insert("a".into(), vec![]);
        cyc.references.insert("b".into(), vec![]);
        cyc.parents.insert("a".into(), "b".into());
        cyc.parents.insert("b".into(), "a".into());
        assert_eq!(cyc.validate().unwrap_err().code(), "format.cycle_detected");
    }

    #[test]
    fn header_validation() {
        let ok = FormatHeader {
            version: 4,
            project_id: "p1".into(),
            created_tick: 1,
            scene_count: 2,
            asset_count: 5,
        };
        assert!(validate_header(&ok).is_empty());
        let bad = FormatHeader {
            version: 0,
            project_id: " ".into(),
            scene_count: 0,
            ..ok
        };
        assert_eq!(validate_header(&bad).len(), 3);
    }
}
