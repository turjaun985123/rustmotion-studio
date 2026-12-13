//! Idempotent artifact commits (RM-1756), backend addressing
//! model (RM-1757), content-addressed cache (RM-1758),
//! reconciliation (RM-1772) and verified-checkpoint resume
//! (RM-1774). Pure logic: backends are addressed/validated
//! here; bytes move in integration code. Partial uploads stay
//! invisible until verified (RM-1796 invariant).
//! Plan 3: G08/G09/G14 (D02/D03/D09/D11/D13/D15/D21/D33/D39).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const ARTIFACT_MODEL_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ArtifactError {
    #[error("invalid artifact: {0}")]
    Invalid(String),
    #[error("commit conflict: {0}")]
    Conflict(String),
    #[error("verification failed: {0}")]
    Verification(String),
    #[error("unknown artifact: {0}")]
    Unknown(String),
}
pub type AResult<T> = Result<T, ArtifactError>;
fn invalid(m: impl Into<String>) -> ArtifactError {
    ArtifactError::Invalid(m.into())
}
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn check_digest(d: &str) -> AResult<()> {
    if d.len() != 64
        || !d
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(invalid(format!("digest must be 64 lowercase hex: '{d}'")));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Frame,
    ChunkManifest,
    Rig,
    AnimationCache,
    SimulationCache,
    Preview,
    FinalVideo,
    AudioStem,
    CaptionTrack,
    Manifest,
    Checkpoint,
}
impl ArtifactKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Frame => "frame",
            Self::ChunkManifest => "chunk_manifest",
            Self::Rig => "rig",
            Self::AnimationCache => "animation_cache",
            Self::SimulationCache => "simulation_cache",
            Self::Preview => "preview",
            Self::FinalVideo => "final_video",
            Self::AudioStem => "audio_stem",
            Self::CaptionTrack => "caption_track",
            Self::Manifest => "manifest",
            Self::Checkpoint => "checkpoint",
        }
    }
    /// Cacheable kinds for RM-1758.
    pub fn cacheable(self) -> bool {
        matches!(
            self,
            Self::Frame | Self::Rig | Self::AnimationCache | Self::SimulationCache | Self::Preview
        )
    }
}

/// RM-1757 backend addressing. Validation is the security
/// boundary: no `..`, no absolute escapes, no credentials in
/// URIs (secrets are injected separately, RM-1770).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "backend", rename_all = "snake_case")]
pub enum ArtifactBackend {
    Local { root: String },
    NetworkShare { host: String, share: String },
    ObjectStorage { bucket: String, prefix: String },
}
impl ArtifactBackend {
    pub fn validate(&self) -> AResult<()> {
        match self {
            Self::Local { root } => check_path(root, true),
            Self::NetworkShare { host, share } => {
                if host.is_empty() || host.contains(['/', '@', ' ']) {
                    return Err(invalid(format!("invalid share host '{host}'")));
                }
                check_path(share, false)
            }
            Self::ObjectStorage { bucket, prefix } => {
                if bucket.len() < 3
                    || bucket.len() > 63
                    || !bucket
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                {
                    return Err(invalid(format!("invalid bucket name '{bucket}'")));
                }
                if prefix.is_empty() {
                    Ok(())
                } else {
                    check_path(prefix, false)
                }
            }
        }
    }
    /// Content-addressed location for a digest: sharded by the
    /// first two hex chars so directories stay small.
    pub fn locate(&self, tenant: &str, digest: &str) -> AResult<String> {
        self.validate()?;
        check_digest(digest)?;
        if tenant.is_empty() || tenant.contains(['/', '.']) {
            return Err(invalid(format!("invalid tenant '{tenant}'")));
        }
        let shard = &digest[..2];
        Ok(match self {
            Self::Local { root } => {
                format!("{}/{tenant}/{shard}/{digest}", root.trim_end_matches('/'))
            }
            Self::NetworkShare { host, share } => {
                format!(
                    "//{host}/{}/{tenant}/{shard}/{digest}",
                    share.trim_matches('/')
                )
            }
            Self::ObjectStorage { bucket, prefix } => {
                let p = prefix.trim_matches('/');
                if p.is_empty() {
                    format!("s3://{bucket}/{tenant}/{shard}/{digest}")
                } else {
                    format!("s3://{bucket}/{p}/{tenant}/{shard}/{digest}")
                }
            }
        })
    }
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Local { .. } => "local",
            Self::NetworkShare { .. } => "network_share",
            Self::ObjectStorage { .. } => "object_storage",
        }
    }
}
fn check_path(path: &str, allow_absolute: bool) -> AResult<()> {
    if path.is_empty() || path.contains('\0') {
        return Err(invalid("path must be non-empty"));
    }
    if path.contains("://") || path.contains('@') {
        return Err(invalid("credentials/URIs not allowed in backend paths"));
    }
    if !allow_absolute && path.starts_with('/') {
        return Err(invalid(format!("path must be relative: '{path}'")));
    }
    if path.split('/').any(|seg| seg == "..") {
        return Err(invalid(format!("path escape not allowed: '{path}'")));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    /// Upload in progress: invisible to assembly/reconciliation
    /// as a valid artifact (partial-upload invariant).
    #[default]
    Uploading,
    Verified,
    Quarantined,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Artifact {
    pub digest: String,
    pub tenant: String,
    pub kind: ArtifactKind,
    pub size_bytes: u64,
    pub state: ArtifactState,
    pub backend: ArtifactBackend,
    pub location: String,
    pub created_at: u64,
    pub verified_at: Option<u64>,
    pub ref_count: u64,
    pub last_accessed_at: u64,
}

/// RM-1756 commit key: (job, task, digest).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CommitKey {
    pub job_id: String,
    pub task_id: String,
    pub digest: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommitRecord {
    pub key: CommitKey,
    pub committed_at: u64,
    pub worker_id: String,
    pub generation: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommitOutcome {
    Committed,
    AlreadyCommitted,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArtifactStore {
    pub version: u32,
    pub artifacts: BTreeMap<String, Artifact>, // digest -> artifact
    /// "job\0task" -> commit record (first commit wins).
    pub commits: BTreeMap<String, CommitRecord>,
}
impl ArtifactStore {
    pub fn new() -> Self {
        Self {
            version: ARTIFACT_MODEL_VERSION,
            ..Default::default()
        }
    }
    /// Begin (or resume) an upload. Re-beginning the same digest
    /// is idempotent; a size disagreement is corruption.
    pub fn begin_upload(
        &mut self,
        tenant: &str,
        kind: ArtifactKind,
        digest: &str,
        size_bytes: u64,
        backend: ArtifactBackend,
        now: u64,
    ) -> AResult<String> {
        check_digest(digest)?;
        let location = backend.locate(tenant, digest)?;
        if let Some(existing) = self.artifacts.get(digest) {
            if existing.tenant != tenant {
                return Err(ArtifactError::Conflict(
                    "digest already owned by another tenant".into(),
                ));
            }
            if existing.size_bytes != size_bytes {
                return Err(ArtifactError::Conflict(format!(
                    "size mismatch for {digest}: {} vs {size_bytes}",
                    existing.size_bytes
                )));
            }
            return Ok(existing.location.clone());
        }
        self.artifacts.insert(
            digest.into(),
            Artifact {
                digest: digest.into(),
                tenant: tenant.into(),
                kind,
                size_bytes,
                state: ArtifactState::Uploading,
                backend,
                location: location.clone(),
                created_at: now,
                verified_at: None,
                ref_count: 0,
                last_accessed_at: now,
            },
        );
        Ok(location)
    }
    /// Verify uploaded bytes hash to the claimed digest + size.
    /// Only then does the artifact become visible.
    pub fn verify_upload(&mut self, digest: &str, actual_bytes: &[u8], now: u64) -> AResult<()> {
        let actual = sha256_hex(actual_bytes);
        let art = self
            .artifacts
            .get_mut(digest)
            .ok_or_else(|| ArtifactError::Unknown(digest.into()))?;
        if actual != digest || actual_bytes.len() as u64 != art.size_bytes {
            art.state = ArtifactState::Quarantined;
            return Err(ArtifactError::Verification(format!(
                "bytes hash {actual} ({} bytes) != claimed {digest} ({} bytes)",
                actual_bytes.len(),
                art.size_bytes
            )));
        }
        art.state = ArtifactState::Verified;
        art.verified_at = Some(now);
        Ok(())
    }
    /// Verify by re-measured digest (integration hashed the file).
    pub fn verify_measured(
        &mut self,
        digest: &str,
        measured_digest: &str,
        measured_size: u64,
        now: u64,
    ) -> AResult<()> {
        let art = self
            .artifacts
            .get_mut(digest)
            .ok_or_else(|| ArtifactError::Unknown(digest.into()))?;
        if measured_digest != digest || measured_size != art.size_bytes {
            art.state = ArtifactState::Quarantined;
            return Err(ArtifactError::Verification(format!(
                "measured {measured_digest}/{measured_size} != claimed {digest}/{}",
                art.size_bytes
            )));
        }
        art.state = ArtifactState::Verified;
        art.verified_at = Some(now);
        Ok(())
    }
    pub fn is_usable(&self, tenant: &str, digest: &str) -> bool {
        self.artifacts
            .get(digest)
            .map(|a| a.tenant == tenant && a.state == ArtifactState::Verified)
            .unwrap_or(false)
    }
    /// RM-1756 exactly-once commit. Artifact must be verified.
    pub fn commit(
        &mut self,
        job_id: &str,
        task_id: &str,
        digest: &str,
        worker_id: &str,
        generation: u64,
        now: u64,
    ) -> AResult<CommitOutcome> {
        check_digest(digest)?;
        let slot = format!("{job_id}\0{task_id}");
        if let Some(existing) = self.commits.get(&slot) {
            return if existing.key.digest == digest {
                Ok(CommitOutcome::AlreadyCommitted)
            } else {
                Err(ArtifactError::Conflict(format!(
                    "task {task_id} already committed digest {}",
                    existing.key.digest
                )))
            };
        }
        let art = self
            .artifacts
            .get_mut(digest)
            .ok_or_else(|| ArtifactError::Unknown(digest.into()))?;
        if art.state != ArtifactState::Verified {
            return Err(ArtifactError::Verification(format!(
                "artifact {digest} is {:?}, not verified; partial uploads cannot commit",
                art.state
            )));
        }
        art.ref_count += 1;
        self.commits.insert(
            slot,
            CommitRecord {
                key: CommitKey {
                    job_id: job_id.into(),
                    task_id: task_id.into(),
                    digest: digest.into(),
                },
                committed_at: now,
                worker_id: worker_id.into(),
                generation,
            },
        );
        Ok(CommitOutcome::Committed)
    }
    pub fn add_ref(&mut self, digest: &str, now: u64) -> AResult<()> {
        let art = self
            .artifacts
            .get_mut(digest)
            .ok_or_else(|| ArtifactError::Unknown(digest.into()))?;
        art.ref_count += 1;
        art.last_accessed_at = now;
        Ok(())
    }
    pub fn release_ref(&mut self, digest: &str) -> AResult<u64> {
        let art = self
            .artifacts
            .get_mut(digest)
            .ok_or_else(|| ArtifactError::Unknown(digest.into()))?;
        art.ref_count = art.ref_count.saturating_sub(1);
        Ok(art.ref_count)
    }
}

/// RM-1758 content-addressed cache with byte budget + LRU
/// eviction. Key = digest of (kind, input digest, params
/// digest, engine version): same inputs, same cache entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CacheEntry {
    pub key: String,
    pub artifact_digest: String,
    pub kind: ArtifactKind,
    pub size_bytes: u64,
    pub created_at: u64,
    pub last_hit_at: u64,
    pub hits: u64,
}
pub fn cache_key(
    kind: ArtifactKind,
    input_digest: &str,
    params_digest: &str,
    engine: &str,
) -> String {
    sha256_hex(format!("{}|{input_digest}|{params_digest}|{engine}", kind.as_str()).as_bytes())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentCache {
    pub budget_bytes: u64,
    pub entries: BTreeMap<String, CacheEntry>,
    pub total_hits: u64,
    pub total_misses: u64,
    pub evictions: u64,
}
impl ContentCache {
    pub fn new(budget_bytes: u64) -> AResult<Self> {
        if budget_bytes == 0 {
            return Err(invalid("cache budget must be > 0"));
        }
        Ok(Self {
            budget_bytes,
            entries: BTreeMap::new(),
            total_hits: 0,
            total_misses: 0,
            evictions: 0,
        })
    }
    pub fn used_bytes(&self) -> u64 {
        self.entries.values().map(|e| e.size_bytes).sum()
    }
    pub fn lookup(&mut self, key: &str, now: u64) -> Option<String> {
        match self.entries.get_mut(key) {
            Some(entry) => {
                entry.hits += 1;
                entry.last_hit_at = now;
                self.total_hits += 1;
                Some(entry.artifact_digest.clone())
            }
            None => {
                self.total_misses += 1;
                None
            }
        }
    }
    /// Insert, evicting least-recently-hit entries until the new
    /// entry fits. Entries larger than the whole budget are
    /// refused (returned as evicted-immediately, not stored).
    pub fn insert(&mut self, entry: CacheEntry) -> AResult<Vec<String>> {
        if !entry.kind.cacheable() {
            return Err(invalid(format!(
                "kind {} is not cacheable",
                entry.kind.as_str()
            )));
        }
        check_digest(&entry.artifact_digest)?;
        if entry.size_bytes > self.budget_bytes {
            return Ok(vec![entry.key]);
        }
        self.entries.remove(&entry.key);
        let mut evicted = Vec::new();
        while self.used_bytes() + entry.size_bytes > self.budget_bytes {
            let victim = self
                .entries
                .values()
                .min_by(|a, b| {
                    a.last_hit_at
                        .cmp(&b.last_hit_at)
                        .then(a.created_at.cmp(&b.created_at))
                        .then(a.key.cmp(&b.key))
                })
                .map(|e| e.key.clone());
            match victim {
                Some(key) => {
                    self.entries.remove(&key);
                    self.evictions += 1;
                    evicted.push(key);
                }
                None => break,
            }
        }
        self.entries.insert(entry.key.clone(), entry);
        Ok(evicted)
    }
    pub fn hit_rate_permille(&self) -> Option<u32> {
        let total = self.total_hits + self.total_misses;
        (total > 0).then(|| ((self.total_hits * 1000) / total) as u32)
    }
}

/// RM-1772 reconciliation: compare expected manifest digests
/// against what a backend scan actually found.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReconciliationReport {
    pub ok: Vec<String>,
    pub missing: Vec<String>,
    pub corrupt: Vec<String>,
    pub duplicate_locations: Vec<String>,
    pub orphaned: Vec<String>,
    pub unverified: Vec<String>,
}
impl ReconciliationReport {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty()
            && self.corrupt.is_empty()
            && self.duplicate_locations.is_empty()
            && self.orphaned.is_empty()
            && self.unverified.is_empty()
    }
    pub fn needs_repair(&self) -> Vec<String> {
        let mut v = self.missing.clone();
        v.extend(self.corrupt.iter().cloned());
        v.sort();
        v.dedup();
        v
    }
}
/// `found`: digest -> locations where the scan saw it, with the
/// re-measured digest per location in `measured`.
pub fn reconcile(
    store: &ArtifactStore,
    tenant: &str,
    expected: &BTreeSet<String>,
    found: &BTreeMap<String, Vec<String>>,
    measured: &BTreeMap<String, String>,
) -> ReconciliationReport {
    let mut report = ReconciliationReport::default();
    for digest in expected {
        match found.get(digest) {
            None => report.missing.push(digest.clone()),
            Some(locations) => {
                if locations.len() > 1 {
                    report.duplicate_locations.push(digest.clone());
                }
                let measured_ok = measured.get(digest).map(|m| m == digest).unwrap_or(false);
                if !measured_ok {
                    report.corrupt.push(digest.clone());
                } else if !store.is_usable(tenant, digest) {
                    report.unverified.push(digest.clone());
                } else {
                    report.ok.push(digest.clone());
                }
            }
        }
    }
    for digest in found.keys() {
        if !expected.contains(digest) {
            let referenced = store
                .artifacts
                .get(digest)
                .map(|a| a.ref_count > 0 && a.tenant == tenant)
                .unwrap_or(false);
            if !referenced {
                report.orphaned.push(digest.clone());
            }
        }
    }
    report
}

/// RM-1774 checkpoint: verified unit set + job definition
/// digest. Resume only from a checkpoint whose definition
/// matches and whose artifacts all re-verify.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub job_id: String,
    pub definition_digest: String,
    pub completed_units: BTreeSet<u64>,
    pub unit_digests: BTreeMap<u64, String>,
    pub created_at: u64,
    pub checkpoint_digest: String,
}
impl Checkpoint {
    pub fn new(
        job_id: &str,
        definition_digest: &str,
        unit_digests: BTreeMap<u64, String>,
        now: u64,
    ) -> AResult<Self> {
        check_digest(definition_digest)?;
        for d in unit_digests.values() {
            check_digest(d)?;
        }
        let completed_units: BTreeSet<u64> = unit_digests.keys().copied().collect();
        let mut cp = Self {
            job_id: job_id.into(),
            definition_digest: definition_digest.into(),
            completed_units,
            unit_digests,
            created_at: now,
            checkpoint_digest: String::new(),
        };
        cp.checkpoint_digest = cp.compute_digest();
        Ok(cp)
    }
    fn compute_digest(&self) -> String {
        let units: Vec<String> = self
            .unit_digests
            .iter()
            .map(|(u, d)| format!("{u}:{d}"))
            .collect();
        sha256_hex(
            format!(
                "{}|{}|{}",
                self.job_id,
                self.definition_digest,
                units.join(",")
            )
            .as_bytes(),
        )
    }
    pub fn verify_self(&self) -> bool {
        self.checkpoint_digest == self.compute_digest()
            && self.completed_units == self.unit_digests.keys().copied().collect()
    }
    /// Units still to run, given the full unit range.
    pub fn remaining(&self, total_units: u64) -> Vec<u64> {
        (0..total_units)
            .filter(|u| !self.completed_units.contains(u))
            .collect()
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResumePlan {
    pub job_id: String,
    pub reuse_units: Vec<u64>,
    pub rerun_units: Vec<u64>,
}
pub fn plan_resume(
    checkpoint: &Checkpoint,
    expected_definition_digest: &str,
    total_units: u64,
    store: &ArtifactStore,
    tenant: &str,
) -> AResult<ResumePlan> {
    if !checkpoint.verify_self() {
        return Err(ArtifactError::Verification(
            "checkpoint digest mismatch (tampered or torn write)".into(),
        ));
    }
    if checkpoint.definition_digest != expected_definition_digest {
        return Err(ArtifactError::Verification(
            "checkpoint definition does not match job definition".into(),
        ));
    }
    let mut reuse = Vec::new();
    let mut rerun = Vec::new();
    for unit in 0..total_units {
        match checkpoint.unit_digests.get(&unit) {
            Some(digest) if store.is_usable(tenant, digest) => reuse.push(unit),
            _ => rerun.push(unit),
        }
    }
    Ok(ResumePlan {
        job_id: checkpoint.job_id.clone(),
        reuse_units: reuse,
        rerun_units: rerun,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn backend() -> ArtifactBackend {
        ArtifactBackend::ObjectStorage {
            bucket: "rm-artifacts".into(),
            prefix: "prod".into(),
        }
    }
    fn store_with(bytes: &[u8]) -> (ArtifactStore, String) {
        let digest = sha256_hex(bytes);
        let mut s = ArtifactStore::new();
        s.begin_upload(
            "tenant-a",
            ArtifactKind::Frame,
            &digest,
            bytes.len() as u64,
            backend(),
            100,
        )
        .unwrap();
        (s, digest)
    }
    #[test]
    fn backend_addressing_and_validation() {
        let d = "a".repeat(64);
        assert_eq!(
            backend().locate("tenant-a", &d).unwrap(),
            format!("s3://rm-artifacts/prod/tenant-a/aa/{d}")
        );
        let local = ArtifactBackend::Local {
            root: "/srv/rm".into(),
        };
        assert!(local
            .locate("tenant-a", &d)
            .unwrap()
            .starts_with("/srv/rm/"));
        assert!(ArtifactBackend::Local {
            root: "../escape".into()
        }
        .validate()
        .is_err());
        assert!(ArtifactBackend::ObjectStorage {
            bucket: "Bad_Bucket".into(),
            prefix: String::new()
        }
        .validate()
        .is_err());
        assert!(backend().locate("../evil", &d).is_err());
    }
    #[test]
    fn partial_upload_invisible_until_verified() {
        let (mut s, digest) = store_with(b"frame-bytes");
        assert!(!s.is_usable("tenant-a", &digest));
        assert!(s.commit("job", "task", &digest, "w1", 1, 101).is_err());
        assert!(s.verify_upload(&digest, b"wrong-bytes", 102).is_err());
        assert_eq!(s.artifacts[&digest].state, ArtifactState::Quarantined);
        let (mut s2, d2) = store_with(b"frame-bytes");
        s2.verify_upload(&d2, b"frame-bytes", 102).unwrap();
        assert!(s2.is_usable("tenant-a", &d2));
        assert!(!s2.is_usable("tenant-b", &d2));
    }
    #[test]
    fn idempotent_commit_exactly_once() {
        let (mut s, digest) = store_with(b"data");
        s.verify_upload(&digest, b"data", 101).unwrap();
        assert_eq!(
            s.commit("job", "task", &digest, "w1", 1, 102).unwrap(),
            CommitOutcome::Committed
        );
        assert_eq!(
            s.commit("job", "task", &digest, "w2", 2, 103).unwrap(),
            CommitOutcome::AlreadyCommitted
        );
        let (other_bytes, other) = (b"other".as_slice(), sha256_hex(b"other"));
        s.begin_upload(
            "tenant-a",
            ArtifactKind::Frame,
            &other,
            other_bytes.len() as u64,
            backend(),
            104,
        )
        .unwrap();
        s.verify_upload(&other, other_bytes, 105).unwrap();
        assert!(s.commit("job", "task", &other, "w2", 2, 106).is_err());
    }
    #[test]
    fn cache_lru_eviction_and_keys() {
        let key = cache_key(
            ArtifactKind::Frame,
            &"a".repeat(64),
            &"b".repeat(64),
            "0.20",
        );
        assert_eq!(key.len(), 64);
        let mut cache = ContentCache::new(100).unwrap();
        let entry = |k: &str, size: u64, at: u64| CacheEntry {
            key: k.into(),
            artifact_digest: "c".repeat(64),
            kind: ArtifactKind::Frame,
            size_bytes: size,
            created_at: at,
            last_hit_at: at,
            hits: 0,
        };
        cache.insert(entry("k1", 60, 1)).unwrap();
        cache.insert(entry("k2", 40, 2)).unwrap();
        assert!(cache.lookup("k1", 10).is_some()); // k1 now hottest
        assert!(cache.lookup("nope", 10).is_none());
        let evicted = cache.insert(entry("k3", 50, 11)).unwrap();
        assert_eq!(evicted, vec!["k2".to_string(), "k1".to_string()]);
        assert_eq!(cache.used_bytes(), 50);
        assert_eq!(cache.hit_rate_permille(), Some(500));
        // Oversize entry refused, non-cacheable rejected.
        assert_eq!(
            cache.insert(entry("big", 10_000, 12)).unwrap(),
            vec!["big".to_string()]
        );
        let mut bad = entry("k4", 1, 12);
        bad.kind = ArtifactKind::FinalVideo;
        assert!(cache.insert(bad).is_err());
    }
    #[test]
    fn reconciliation_categories() {
        let (mut s, good) = store_with(b"good");
        s.verify_upload(&good, b"good", 101).unwrap();
        let missing = "d".repeat(64);
        let corrupt = "e".repeat(64);
        let orphan = "f".repeat(64);
        let expected: BTreeSet<String> = [good.clone(), missing.clone(), corrupt.clone()].into();
        let mut found = BTreeMap::new();
        found.insert(good.clone(), vec!["loc1".into()]);
        found.insert(corrupt.clone(), vec!["loc2".into(), "loc3".into()]);
        found.insert(orphan.clone(), vec!["loc4".into()]);
        let mut measured = BTreeMap::new();
        measured.insert(good.clone(), good.clone());
        measured.insert(corrupt.clone(), "0".repeat(64));
        let report = reconcile(&s, "tenant-a", &expected, &found, &measured);
        assert_eq!(report.ok, vec![good]);
        assert_eq!(report.missing, vec![missing]);
        assert_eq!(report.corrupt, vec![corrupt.clone()]);
        assert_eq!(report.duplicate_locations, vec![corrupt]);
        assert_eq!(report.orphaned, vec![orphan]);
        assert!(!report.is_clean());
        assert_eq!(report.needs_repair().len(), 2);
    }
    #[test]
    fn checkpoint_resume_reuses_only_verified() {
        let def = "a".repeat(64);
        let (mut s, d0) = store_with(b"unit0");
        s.verify_upload(&d0, b"unit0", 101).unwrap();
        let d1 = sha256_hex(b"unit1"); // never uploaded
        let mut units = BTreeMap::new();
        units.insert(0, d0);
        units.insert(1, d1);
        let cp = Checkpoint::new("job", &def, units, 200).unwrap();
        assert!(cp.verify_self());
        let plan = plan_resume(&cp, &def, 3, &s, "tenant-a").unwrap();
        assert_eq!(plan.reuse_units, vec![0]);
        assert_eq!(plan.rerun_units, vec![1, 2]);
        assert!(plan_resume(&cp, &"b".repeat(64), 3, &s, "tenant-a").is_err());
        let mut tampered = cp.clone();
        tampered.unit_digests.insert(2, "c".repeat(64));
        assert!(!tampered.verify_self());
        assert!(plan_resume(&tampered, &def, 3, &s, "tenant-a").is_err());
    }
    #[test]
    fn cross_tenant_digest_conflict() {
        let (mut s, digest) = store_with(b"data");
        assert!(s
            .begin_upload("tenant-b", ArtifactKind::Frame, &digest, 4, backend(), 101)
            .is_err());
        assert!(s
            .begin_upload(
                "tenant-a",
                ArtifactKind::Frame,
                &digest,
                999,
                backend(),
                101
            )
            .is_err());
    }
}
