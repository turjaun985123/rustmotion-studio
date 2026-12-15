//! Local-first substitutes for the external-service items
//! (docs/mega/local-first-wave.md): consent-gated telemetry
//! and crash reporting to a loopback collector, artifact
//! backends (filesystem / network-filesystem / loopback
//! object HTTP, S3-shaped multipart), a signed local
//! marketplace index, a loopback share/review/webhook/job
//! API server, and an offline versioned docs bundle.
//!
//! Honest limits, stated once for the whole module: every
//! network endpoint here binds and connects to loopback
//! only and refuses non-loopback addresses; there is no
//! hosted service, account, payment, TLS, or real AWS S3.
//! The S3 surface is an S3-*shaped* multipart protocol
//! executed against the loopback server. Catalog signing
//! is HMAC-SHA256 with a local key file, not a public-key
//! publisher identity.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub type LfResult<T> = Result<T, String>;

fn err<T>(msg: impl Into<String>) -> LfResult<T> {
    Err(msg.into())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex(&h.finalize())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// HMAC-SHA256 (RFC 2104) over the workspace sha2 crate.
pub fn hmac_sha256_hex(key: &[u8], msg: &[u8]) -> String {
    let mut k = if key.len() > 64 {
        let mut h = Sha256::new();
        h.update(key);
        h.finalize().to_vec()
    } else {
        key.to_vec()
    };
    k.resize(64, 0);
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(msg);
    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(inner.finalize());
    hex(&outer.finalize())
}

fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn ensure_loopback(addr: SocketAddr) -> LfResult<()> {
    if addr.ip().is_loopback() {
        Ok(())
    } else {
        err(format!(
            "refusing non-loopback address {addr}: local-first only"
        ))
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn valid_key(key: &str) -> LfResult<()> {
    if key.is_empty()
        || key.starts_with('/')
        || key.contains('\\')
        || key.split('/').any(|p| p == ".." || p.is_empty())
    {
        return err(format!("invalid object key {key:?}"));
    }
    Ok(())
}

// ----------------------------------------------------------------
// Telemetry + crash reporting (RM-0595, RM-1676, RM-1932, RM-1979)
// ----------------------------------------------------------------

/// Persisted consent. Defaults to fully off; nothing is
/// sent until the user grants, and revoke stops sends.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Consent {
    pub telemetry: bool,
    pub crash: bool,
}

pub struct ConsentStore {
    path: PathBuf,
}

impl ConsentStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
    pub fn load(&self) -> Consent {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, consent: Consent) -> LfResult<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(
            &self.path,
            serde_json::to_string(&consent).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
}

/// A feature-usage event. By construction it cannot carry
/// scene content, user text, or paths: the feature name is
/// an allowlisted token and the only payload is a count.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub feature: String,
    pub count: u64,
    pub engine_version: String,
}

impl TelemetryEvent {
    pub fn new(feature: &str, count: u64, engine_version: &str) -> LfResult<Self> {
        if feature.is_empty()
            || !feature
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            return err(format!(
                "telemetry feature {feature:?} is not an allowlisted token"
            ));
        }
        if engine_version.contains('/') || engine_version.contains(' ') {
            return err("telemetry version must not carry paths or text");
        }
        Ok(Self {
            feature: feature.to_string(),
            count,
            engine_version: engine_version.to_string(),
        })
    }
    /// Assert the serialized form carries no forbidden keys.
    pub fn assert_clean(&self) -> LfResult<()> {
        let v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        assert_no_forbidden(&v)
    }
}

fn assert_no_forbidden(v: &Value) -> LfResult<()> {
    const FORBIDDEN: [&str; 8] = [
        "scene", "text", "path", "file", "user", "host", "title", "name",
    ];
    if let Value::Object(map) = v {
        for (k, val) in map {
            if FORBIDDEN.contains(&k.as_str()) {
                return err(format!("forbidden telemetry/crash key {k:?}"));
            }
            assert_no_forbidden(val)?;
        }
    }
    Ok(())
}

/// Redacted crash report: error kind + function names only.
/// Paths, home directories, emails, and file:line locations
/// are stripped before anything leaves the process.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrashReport {
    pub kind: String,
    pub frames: Vec<String>,
    pub engine_version: String,
}

fn redact_token(tok: &str) -> Option<String> {
    if tok.contains('/') || tok.contains('\\') || tok.contains('@') {
        return None;
    }
    // Strip trailing :line:col locations, keeping :: paths.
    let mut base = tok;
    while let Some((head, tail)) = base.rsplit_once(':') {
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            base = head;
        } else {
            break;
        }
    }
    if base.is_empty() {
        None
    } else {
        Some(base.to_string())
    }
}

impl CrashReport {
    pub fn redact(kind: &str, raw_frames: &[&str], engine_version: &str) -> LfResult<Self> {
        let kind = redact_token(kind).ok_or("crash kind carried a path")?;
        let frames: Vec<String> = raw_frames
            .iter()
            .filter_map(|f| f.split_whitespace().filter_map(redact_token).next())
            .collect();
        let report = Self {
            kind,
            frames,
            engine_version: engine_version.to_string(),
        };
        report.assert_clean()?;
        Ok(report)
    }
    pub fn assert_clean(&self) -> LfResult<()> {
        let text = serde_json::to_string(self).map_err(|e| e.to_string())?;
        if text.contains('/') || text.contains('@') {
            return err("crash report still carries a path or address");
        }
        Ok(())
    }
}

pub fn send_telemetry(
    consent: Consent,
    collector: SocketAddr,
    event: &TelemetryEvent,
) -> LfResult<()> {
    if !consent.telemetry {
        return err("telemetry consent is off; nothing sent");
    }
    event.assert_clean()?;
    let body =
        serde_json::to_vec(&json!({"consent": true, "event": event})).map_err(|e| e.to_string())?;
    let (status, _, _) = http_request(collector, "POST", "/telemetry", &[], &body)?;
    if status == 202 {
        Ok(())
    } else {
        err(format!("collector rejected telemetry: HTTP {status}"))
    }
}

pub fn send_crash(consent: Consent, collector: SocketAddr, report: &CrashReport) -> LfResult<()> {
    if !consent.crash {
        return err("crash-report consent is off; nothing sent");
    }
    report.assert_clean()?;
    let body = serde_json::to_vec(&json!({"consent": true, "report": report}))
        .map_err(|e| e.to_string())?;
    let (status, _, _) = http_request(collector, "POST", "/crash", &[], &body)?;
    if status == 202 {
        Ok(())
    } else {
        err(format!("collector rejected crash report: HTTP {status}"))
    }
}

// ----------------------------------------------------------------
// Artifact backends (RM-0661, RM-1757, RM-0662, RM-0885,
// RM-1632, RM-1662, RM-0884)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObjectMeta {
    pub key: String,
    pub size: u64,
    /// ETag is the SHA-256 of the object bytes.
    pub etag: String,
}

/// One interface over local, network-filesystem, and
/// loopback object-storage backends.
pub trait ArtifactBackend {
    fn kind(&self) -> &'static str;
    fn put(&self, key: &str, bytes: &[u8]) -> LfResult<ObjectMeta>;
    fn get(&self, key: &str) -> LfResult<Vec<u8>>;
    fn get_range(&self, key: &str, start: u64, end_inclusive: u64) -> LfResult<Vec<u8>>;
    fn head(&self, key: &str) -> LfResult<ObjectMeta>;
    fn list(&self, prefix: &str) -> LfResult<Vec<ObjectMeta>>;
}

/// Filesystem backend. `network` marks a mounted network
/// filesystem root; the execution is identical, the label
/// is honest about what was exercised.
pub struct FsBackend {
    root: PathBuf,
    network: bool,
}

impl FsBackend {
    pub fn local(root: PathBuf) -> Self {
        Self {
            root,
            network: false,
        }
    }
    pub fn network_fs(root: PathBuf) -> Self {
        Self {
            root,
            network: true,
        }
    }
    fn path(&self, key: &str) -> LfResult<PathBuf> {
        valid_key(key)?;
        Ok(self.root.join(key))
    }
}

impl ArtifactBackend for FsBackend {
    fn kind(&self) -> &'static str {
        if self.network {
            "network-filesystem"
        } else {
            "local-filesystem"
        }
    }
    fn put(&self, key: &str, bytes: &[u8]) -> LfResult<ObjectMeta> {
        let path = self.path(key)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(ObjectMeta {
            key: key.to_string(),
            size: bytes.len() as u64,
            etag: sha256_hex(bytes),
        })
    }
    fn get(&self, key: &str) -> LfResult<Vec<u8>> {
        std::fs::read(self.path(key)?).map_err(|e| e.to_string())
    }
    fn get_range(&self, key: &str, start: u64, end_inclusive: u64) -> LfResult<Vec<u8>> {
        let bytes = self.get(key)?;
        slice_range(&bytes, start, end_inclusive)
    }
    fn head(&self, key: &str) -> LfResult<ObjectMeta> {
        let bytes = self.get(key)?;
        Ok(ObjectMeta {
            key: key.to_string(),
            size: bytes.len() as u64,
            etag: sha256_hex(&bytes),
        })
    }
    fn list(&self, prefix: &str) -> LfResult<Vec<ObjectMeta>> {
        let mut out = Vec::new();
        fn walk(dir: &Path, root: &Path, out: &mut Vec<ObjectMeta>) -> LfResult<()> {
            for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, root, out)?;
                } else if let Ok(rel) = path.strip_prefix(root) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
                    out.push(ObjectMeta {
                        key,
                        size: bytes.len() as u64,
                        etag: sha256_hex(&bytes),
                    });
                }
            }
            Ok(())
        }
        if self.root.exists() {
            walk(&self.root, &self.root, &mut out)?;
        }
        out.retain(|m| m.key.starts_with(prefix));
        out.sort_by(|a, b| a.key.cmp(&b.key));
        Ok(out)
    }
}

fn slice_range(bytes: &[u8], start: u64, end_inclusive: u64) -> LfResult<Vec<u8>> {
    if start > end_inclusive || start as usize >= bytes.len() && !bytes.is_empty() {
        return err(format!(
            "range {start}-{end_inclusive} outside {} bytes",
            bytes.len()
        ));
    }
    let end = (end_inclusive as usize).min(bytes.len().saturating_sub(1));
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    Ok(bytes[start as usize..=end].to_vec())
}

/// Loopback HTTP object backend: range requests, ETag
/// verification on every full get.
pub struct LoopbackHttpBackend {
    addr: SocketAddr,
    token: String,
}

impl LoopbackHttpBackend {
    pub fn new(addr: SocketAddr, token: impl Into<String>) -> LfResult<Self> {
        ensure_loopback(addr)?;
        Ok(Self {
            addr,
            token: token.into(),
        })
    }
    fn auth(&self) -> Vec<(String, String)> {
        vec![("Authorization".into(), format!("Bearer {}", self.token))]
    }
}

impl ArtifactBackend for LoopbackHttpBackend {
    fn kind(&self) -> &'static str {
        "loopback-object-http"
    }
    fn put(&self, key: &str, bytes: &[u8]) -> LfResult<ObjectMeta> {
        valid_key(key)?;
        let (status, _, body) = http_request(
            self.addr,
            "PUT",
            &format!("/objects/{key}"),
            &self.auth(),
            bytes,
        )?;
        if status != 201 {
            return err(format!("object put failed: HTTP {status}"));
        }
        serde_json::from_slice(&body).map_err(|e| e.to_string())
    }
    fn get(&self, key: &str) -> LfResult<Vec<u8>> {
        valid_key(key)?;
        let (status, headers, body) = http_request(
            self.addr,
            "GET",
            &format!("/objects/{key}"),
            &self.auth(),
            &[],
        )?;
        if status != 200 {
            return err(format!("object get failed: HTTP {status}"));
        }
        if let Some(etag) = headers.get("etag") {
            if sha256_hex(&body) != *etag {
                return err("object ETag mismatch: bytes corrupted in transit");
            }
        }
        Ok(body)
    }
    fn get_range(&self, key: &str, start: u64, end_inclusive: u64) -> LfResult<Vec<u8>> {
        valid_key(key)?;
        let mut headers = self.auth();
        headers.push(("Range".into(), format!("bytes={start}-{end_inclusive}")));
        let (status, _, body) =
            http_request(self.addr, "GET", &format!("/objects/{key}"), &headers, &[])?;
        if status != 206 {
            return err(format!("range get failed: HTTP {status}"));
        }
        Ok(body)
    }
    fn head(&self, key: &str) -> LfResult<ObjectMeta> {
        valid_key(key)?;
        let (status, headers, _) = http_request(
            self.addr,
            "HEAD",
            &format!("/objects/{key}"),
            &self.auth(),
            &[],
        )?;
        if status != 200 {
            return err(format!("object head failed: HTTP {status}"));
        }
        Ok(ObjectMeta {
            key: key.to_string(),
            size: headers
                .get("content-length")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            etag: headers.get("etag").cloned().unwrap_or_default(),
        })
    }
    fn list(&self, prefix: &str) -> LfResult<Vec<ObjectMeta>> {
        let (status, _, body) = http_request(
            self.addr,
            "GET",
            &format!("/objects?prefix={prefix}"),
            &self.auth(),
            &[],
        )?;
        if status != 200 {
            return err(format!("object list failed: HTTP {status}"));
        }
        serde_json::from_slice(&body).map_err(|e| e.to_string())
    }
}

/// Stream an object to a writer in range chunks (RM-1662).
pub fn stream_object(
    backend: &dyn ArtifactBackend,
    key: &str,
    chunk: u64,
    out: &mut dyn Write,
) -> LfResult<u64> {
    let meta = backend.head(key)?;
    let mut offset = 0u64;
    while offset < meta.size {
        let end = (offset + chunk - 1).min(meta.size - 1);
        let bytes = backend.get_range(key, offset, end)?;
        out.write_all(&bytes).map_err(|e| e.to_string())?;
        offset += bytes.len() as u64;
    }
    Ok(offset)
}

/// S3-shaped multipart upload against the loopback server
/// (RM-0662): initiate, per-part SHA-256 checksum verified
/// server-side, complete with total checksum verification,
/// per-part retries. Not AWS S3; no account, no network
/// beyond loopback.
pub fn multipart_put(
    addr: SocketAddr,
    token: &str,
    bucket: &str,
    key: &str,
    bytes: &[u8],
    part_size: usize,
) -> LfResult<ObjectMeta> {
    ensure_loopback(addr)?;
    valid_key(key)?;
    if part_size == 0 {
        return err("part_size must be > 0");
    }
    let auth = vec![("Authorization".into(), format!("Bearer {token}"))];
    let (status, _, body) = http_request(
        addr,
        "POST",
        &format!("/s3/{bucket}/{key}?uploads"),
        &auth,
        &[],
    )?;
    if status != 200 {
        return err(format!("multipart initiate failed: HTTP {status}"));
    }
    let init: Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let upload_id = init["upload_id"]
        .as_str()
        .ok_or("initiate response missing upload_id")?
        .to_string();
    let mut part_numbers = Vec::new();
    for (i, part) in bytes.chunks(part_size).enumerate() {
        let n = i + 1;
        let mut headers = auth.clone();
        headers.push(("x-amz-checksum-sha256".into(), sha256_hex(part)));
        let mut last = String::new();
        let mut ok = false;
        for _attempt in 0..3 {
            match http_request(
                addr,
                "PUT",
                &format!("/s3/{bucket}/{key}?partNumber={n}&uploadId={upload_id}"),
                &headers,
                part,
            ) {
                Ok((200, _, _)) => {
                    ok = true;
                    break;
                }
                Ok((s, _, _)) => last = format!("HTTP {s}"),
                Err(e) => last = e,
            }
        }
        if !ok {
            let _ = http_request(
                addr,
                "DELETE",
                &format!("/s3/{bucket}/{key}?uploadId={upload_id}"),
                &auth,
                &[],
            );
            return err(format!("multipart part {n} failed after retries: {last}"));
        }
        part_numbers.push(n);
    }
    let complete = json!({
        "parts": part_numbers,
        "sha256": sha256_hex(bytes),
    });
    let (status, _, body) = http_request(
        addr,
        "POST",
        &format!("/s3/{bucket}/{key}?uploadId={upload_id}"),
        &auth,
        &serde_json::to_vec(&complete).map_err(|e| e.to_string())?,
    )?;
    if status != 200 {
        return err(format!("multipart complete failed: HTTP {status}"));
    }
    serde_json::from_slice(&body).map_err(|e| e.to_string())
}

/// Download with retry, resume from a `.part` file, and a
/// verified cache (RM-0884, RM-1632). Returns
/// `(bytes_written, cache_hit)`.
pub fn download_resumable(
    backend: &dyn ArtifactBackend,
    key: &str,
    dest: &Path,
    chunk: u64,
    attempts: u32,
) -> LfResult<(u64, bool)> {
    let meta = backend.head(key)?;
    let sidecar = dest.with_extension("etag");
    if dest.exists() {
        if let Ok(cached) = std::fs::read_to_string(&sidecar) {
            if cached.trim() == meta.etag {
                let bytes = std::fs::read(dest).map_err(|e| e.to_string())?;
                if sha256_hex(&bytes) == meta.etag {
                    return Ok((bytes.len() as u64, true));
                }
            }
        }
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let part_path = dest.with_extension("part");
    let mut have: Vec<u8> = std::fs::read(&part_path).unwrap_or_default();
    if have.len() as u64 > meta.size {
        have.clear();
    }
    while (have.len() as u64) < meta.size {
        let start = have.len() as u64;
        let end = (start + chunk - 1).min(meta.size - 1);
        let mut last = String::new();
        let mut got = None;
        for _ in 0..attempts.max(1) {
            match backend.get_range(key, start, end) {
                Ok(b) => {
                    got = Some(b);
                    break;
                }
                Err(e) => last = e,
            }
        }
        let bytes = got.ok_or_else(|| format!("range {start}-{end} failed: {last}"))?;
        have.extend_from_slice(&bytes);
        std::fs::write(&part_path, &have).map_err(|e| e.to_string())?;
    }
    if sha256_hex(&have) != meta.etag {
        return err("download checksum mismatch; refusing to install");
    }
    std::fs::write(dest, &have).map_err(|e| e.to_string())?;
    std::fs::write(&sidecar, &meta.etag).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&part_path);
    Ok((have.len() as u64, false))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustState {
    Verified,
    Unverified,
    Rejected,
}

/// Remote (loopback) asset import with checksum, retry,
/// resume, and an explicit trust state (RM-1632).
pub fn import_remote(
    backend: &dyn ArtifactBackend,
    key: &str,
    expected_sha256: Option<&str>,
    dest: &Path,
) -> LfResult<TrustState> {
    let meta = backend.head(key)?;
    if let Some(expected) = expected_sha256 {
        if expected != meta.etag {
            return Ok(TrustState::Rejected);
        }
    }
    download_resumable(backend, key, dest, 64 * 1024, 3)?;
    Ok(if expected_sha256.is_some() {
        TrustState::Verified
    } else {
        TrustState::Unverified
    })
}

/// Asset source adapters (RM-0885): local folder, project
/// bundle (manifest-pinned digests), loopback object store.
pub enum AssetSource {
    LocalFolder(PathBuf),
    ProjectBundle(PathBuf),
    LoopbackObject(LoopbackHttpBackend),
}

impl AssetSource {
    pub fn kind(&self) -> &'static str {
        match self {
            AssetSource::LocalFolder(_) => "local-folder",
            AssetSource::ProjectBundle(_) => "project-bundle",
            AssetSource::LoopbackObject(_) => "loopback-object",
        }
    }
    pub fn resolve(&self, name: &str) -> LfResult<Vec<u8>> {
        valid_key(name)?;
        match self {
            AssetSource::LocalFolder(root) => {
                std::fs::read(root.join(name)).map_err(|e| e.to_string())
            }
            AssetSource::ProjectBundle(root) => {
                let manifest: Value = serde_json::from_str(
                    &std::fs::read_to_string(root.join("bundle.json"))
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
                let want = manifest["assets"][name]
                    .as_str()
                    .ok_or_else(|| format!("asset {name:?} not in bundle manifest"))?;
                let bytes = std::fs::read(root.join(name)).map_err(|e| e.to_string())?;
                if sha256_hex(&bytes) != want {
                    return err(format!("bundle asset {name:?} digest mismatch"));
                }
                Ok(bytes)
            }
            AssetSource::LoopbackObject(backend) => backend.get(name),
        }
    }
}

// ----------------------------------------------------------------
// Signed local marketplace index (RM-0344, RM-0956, RM-1907,
// RM-1925, RM-1929, RM-1933, RM-1934, RM-1935)
// ----------------------------------------------------------------

pub const SPDX_ALLOWLIST: [&str; 6] = [
    "MIT",
    "Apache-2.0",
    "BSD-3-Clause",
    "CC0-1.0",
    "CC-BY-4.0",
    "MPL-2.0",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageFile {
    pub path: String,
    pub sha256: String,
}

/// Marketplace package format, including character presets
/// (RM-0344), with license and compatibility metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageManifest {
    pub name: String,
    pub version: String,
    /// "character-preset" | "plugin" | "preset" | "template"
    pub kind: String,
    pub license: String,
    pub min_engine: String,
    pub max_engine: String,
    pub files: Vec<PackageFile>,
}

fn parse_semver(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    let c = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModerationState {
    Pending,
    Approved,
    Rejected,
    Suspended,
}

/// Moderation/review policy as enforced state transitions
/// (RM-1933). Illegal transitions are refused, not logged.
pub fn moderation_transition(state: ModerationState, action: &str) -> LfResult<ModerationState> {
    use ModerationState::*;
    match (state, action) {
        (Pending, "approve") => Ok(Approved),
        (Pending, "reject") => Ok(Rejected),
        (Approved, "suspend") => Ok(Suspended),
        (Suspended, "reinstate") => Ok(Approved),
        (Rejected, "resubmit") => Ok(Pending),
        _ => err(format!(
            "moderation transition {state:?} + {action:?} is not allowed by policy"
        )),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogEntry {
    pub manifest: PackageManifest,
    pub publisher: String,
    pub state: ModerationState,
    /// Directory holding the package files (local index).
    pub source_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogIndex {
    pub format: u32,
    pub entries: Vec<CatalogEntry>,
}

/// A catalog index signed with a local HMAC key. Verify
/// before install; a tampered index never installs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignedIndex {
    pub index: CatalogIndex,
    pub signature: String,
}

pub fn sign_index(index: CatalogIndex, key: &[u8]) -> LfResult<SignedIndex> {
    let canonical = serde_json::to_vec(&index).map_err(|e| e.to_string())?;
    Ok(SignedIndex {
        signature: hmac_sha256_hex(key, &canonical),
        index,
    })
}

pub fn verify_index(signed: &SignedIndex, key: &[u8]) -> LfResult<()> {
    let canonical = serde_json::to_vec(&signed.index).map_err(|e| e.to_string())?;
    if ct_eq(&hmac_sha256_hex(key, &canonical), &signed.signature) {
        Ok(())
    } else {
        err("catalog signature verification failed; refusing index")
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ConformanceCheck {
    pub name: String,
    pub pass: bool,
    pub detail: String,
}

/// Conformance suite for marketplace/registry packages
/// (RM-1925), run against the real package directory.
pub fn run_conformance(manifest: &PackageManifest, pkg_dir: &Path) -> Vec<ConformanceCheck> {
    let mut checks = Vec::new();
    let mut check = |name: &str, pass: bool, detail: String| {
        checks.push(ConformanceCheck {
            name: name.to_string(),
            pass,
            detail,
        });
    };
    check(
        "name-token",
        !manifest.name.is_empty()
            && manifest
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        manifest.name.clone(),
    );
    check(
        "semver",
        parse_semver(&manifest.version).is_some(),
        manifest.version.clone(),
    );
    check(
        "license-spdx-allowlist",
        SPDX_ALLOWLIST.contains(&manifest.license.as_str()),
        manifest.license.clone(),
    );
    let compat = match (
        parse_semver(&manifest.min_engine),
        parse_semver(&manifest.max_engine),
    ) {
        (Some(lo), Some(hi)) => lo <= hi,
        _ => false,
    };
    check(
        "compatibility-range",
        compat,
        format!("{}..={}", manifest.min_engine, manifest.max_engine),
    );
    check(
        "kind-known",
        ["character-preset", "plugin", "preset", "template"].contains(&manifest.kind.as_str()),
        manifest.kind.clone(),
    );
    let mut files_ok = !manifest.files.is_empty();
    let mut detail = String::new();
    for f in &manifest.files {
        if valid_key(&f.path).is_err() {
            files_ok = false;
            detail = format!("unsafe path {:?}", f.path);
            break;
        }
        match std::fs::read(pkg_dir.join(&f.path)) {
            Ok(bytes) if sha256_hex(&bytes) == f.sha256 => {}
            Ok(_) => {
                files_ok = false;
                detail = format!("digest mismatch {}", f.path);
                break;
            }
            Err(e) => {
                files_ok = false;
                detail = format!("missing {}: {e}", f.path);
                break;
            }
        }
    }
    check("files-present-and-pinned", files_ok, detail);
    if manifest.kind == "character-preset" {
        let preset_ok = manifest.files.iter().any(|f| {
            f.path.ends_with(".json")
                && std::fs::read(pkg_dir.join(&f.path))
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    .map(|v| v.get("character").is_some())
                    .unwrap_or(false)
        });
        check(
            "character-preset-payload",
            preset_ok,
            "preset JSON with a character object".into(),
        );
    }
    checks
}

pub fn conformance_passes(checks: &[ConformanceCheck]) -> bool {
    checks.iter().all(|c| c.pass)
}

/// Install from the signed local index (RM-1929: local
/// files / local registry / local marketplace index).
/// Signature, moderation state, compatibility, license,
/// conformance, and file digests are all verified first.
pub fn install_from_index(
    signed: &SignedIndex,
    key: &[u8],
    name: &str,
    engine_version: &str,
    dest_root: &Path,
    analytics_log: Option<&Path>,
) -> LfResult<PathBuf> {
    verify_index(signed, key)?;
    let entry = signed
        .index
        .entries
        .iter()
        .find(|e| e.manifest.name == name)
        .ok_or_else(|| format!("package {name:?} not in index"))?;
    if entry.state != ModerationState::Approved {
        return err(format!(
            "package {name:?} is {:?}, not Approved; install refused",
            entry.state
        ));
    }
    let engine = parse_semver(engine_version).ok_or("bad engine version")?;
    let lo = parse_semver(&entry.manifest.min_engine).ok_or("bad min_engine")?;
    let hi = parse_semver(&entry.manifest.max_engine).ok_or("bad max_engine")?;
    if engine < lo || engine > hi {
        return err(format!(
            "package {name:?} needs engine {lo:?}..={hi:?}, have {engine_version}"
        ));
    }
    let src = Path::new(&entry.source_dir);
    let checks = run_conformance(&entry.manifest, src);
    if !conformance_passes(&checks) {
        let failed: Vec<&str> = checks
            .iter()
            .filter(|c| !c.pass)
            .map(|c| c.name.as_str())
            .collect();
        return err(format!("conformance failed: {}", failed.join(", ")));
    }
    let dest = dest_root
        .join(&entry.manifest.name)
        .join(&entry.manifest.version);
    for f in &entry.manifest.files {
        let bytes = std::fs::read(src.join(&f.path)).map_err(|e| e.to_string())?;
        if sha256_hex(&bytes) != f.sha256 {
            return err(format!("digest mismatch installing {}", f.path));
        }
        let out = dest.join(&f.path);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&out, &bytes).map_err(|e| e.to_string())?;
    }
    if let Some(log) = analytics_log {
        record_install_analytics(log, &entry.manifest.name, &entry.manifest.version)?;
    }
    Ok(dest)
}

/// Privacy-controlled local usage analytics (RM-1934):
/// package + version + day bucket only. No user, host, or
/// path fields exist in the record shape.
pub fn record_install_analytics(log: &Path, package: &str, version: &str) -> LfResult<()> {
    if let Some(parent) = log.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let record = json!({
        "package": package,
        "version": version,
        "day": now_secs() / 86_400,
    });
    assert_no_forbidden(&record)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|e| e.to_string())?;
    writeln!(f, "{record}").map_err(|e| e.to_string())
}

pub fn analytics_summary(log: &Path) -> LfResult<BTreeMap<String, u64>> {
    let mut counts = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(log) {
        for line in text.lines() {
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                if let Some(pkg) = v["package"].as_str() {
                    *counts.entry(pkg.to_string()).or_insert(0) += 1;
                }
            }
        }
    }
    Ok(counts)
}

// ----------------------------------------------------------------
// Offline versioned docs bundle (RM-0972, RM-1970, RM-0973,
// RM-1971)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocsPage {
    pub slug: String,
    pub title: String,
    pub sha256: String,
    pub links: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocsBundle {
    pub version: String,
    pub pages: Vec<DocsPage>,
    pub broken_links: Vec<String>,
}

fn extract_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b']' && bytes[i + 1] == b'(' {
            if let Some(end) = text[i + 2..].find(')') {
                let target = &text[i + 2..i + 2 + end];
                if target.ends_with(".md") && !target.starts_with("http") {
                    links.push(target.trim_end_matches(".md").to_string());
                }
                i += 2 + end;
                continue;
            }
        }
        i += 1;
    }
    links.sort();
    links.dedup();
    links
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 3)
        .map(|t| t.to_string())
        .collect()
}

/// Build a versioned, offline-readable docs bundle with a
/// local full-text search index and cross-link validation.
/// Output: `<out>/<version>/` pages + `index.json` +
/// `search-index.json`, and `<out>/versions.json`.
pub fn build_docs_bundle(docs_dir: &Path, out_root: &Path, version: &str) -> LfResult<DocsBundle> {
    if parse_semver(version).is_none() {
        return err(format!("docs version {version:?} is not semver"));
    }
    let bundle_dir = out_root.join(version);
    std::fs::create_dir_all(&bundle_dir).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(docs_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".md") {
            names.push(name);
        }
    }
    names.sort();
    let slugs: Vec<String> = names
        .iter()
        .map(|n| n.trim_end_matches(".md").to_string())
        .collect();
    let mut pages = Vec::new();
    let mut broken = Vec::new();
    let mut inverted: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for name in &names {
        let text = std::fs::read_to_string(docs_dir.join(name)).map_err(|e| e.to_string())?;
        let slug = name.trim_end_matches(".md").to_string();
        let title = text
            .lines()
            .find(|l| l.starts_with("# "))
            .map(|l| l.trim_start_matches("# ").trim().to_string())
            .unwrap_or_else(|| slug.clone());
        let links = extract_links(&text);
        for link in &links {
            let base = link.rsplit('/').next().unwrap_or(link);
            if !slugs.iter().any(|s| s == base) {
                broken.push(format!("{slug} -> {link}"));
            }
        }
        for token in tokenize(&text) {
            let entry = inverted.entry(token).or_default();
            if !entry.contains(&slug) {
                entry.push(slug.clone());
            }
        }
        std::fs::write(bundle_dir.join(name), &text).map_err(|e| e.to_string())?;
        pages.push(DocsPage {
            slug,
            title,
            sha256: sha256_hex(text.as_bytes()),
            links,
        });
    }
    let bundle = DocsBundle {
        version: version.to_string(),
        pages,
        broken_links: broken,
    };
    std::fs::write(
        bundle_dir.join("index.json"),
        serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        bundle_dir.join("search-index.json"),
        serde_json::to_string(&inverted).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    // Version registry, matched to released binaries.
    let versions_path = out_root.join("versions.json");
    let mut versions: Vec<String> = std::fs::read_to_string(&versions_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if !versions.contains(&version.to_string()) {
        versions.push(version.to_string());
        versions.sort();
    }
    std::fs::write(
        &versions_path,
        serde_json::to_string_pretty(&versions).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(bundle)
}

/// Offline docs search over the bundle's local index:
/// pages matching every query token, slug order.
pub fn search_docs(bundle_dir: &Path, query: &str) -> LfResult<Vec<String>> {
    let inverted: BTreeMap<String, Vec<String>> = serde_json::from_str(
        &std::fs::read_to_string(bundle_dir.join("search-index.json"))
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let tokens = tokenize(query);
    if tokens.is_empty() {
        return Ok(Vec::new());
    }
    let mut result: Option<Vec<String>> = None;
    for token in &tokens {
        let hits = inverted.get(token).cloned().unwrap_or_default();
        result = Some(match result {
            None => hits,
            Some(prev) => prev.into_iter().filter(|s| hits.contains(s)).collect(),
        });
    }
    Ok(result.unwrap_or_default())
}

// ----------------------------------------------------------------
// Loopback share / review / webhook / job API server
// (RM-0625, RM-0626, RM-1675, RM-1793, RM-0685, RM-1778,
// RM-0686, RM-1779) + telemetry collector sink
// ----------------------------------------------------------------

/// Minimal HTTP/1.1 client, loopback only.
pub fn http_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: &[u8],
) -> LfResult<(u16, BTreeMap<String, String>, Vec<u8>)> {
    ensure_loopback(addr)?;
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_secs(5)).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    stream.write_all(body).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("malformed HTTP response")?;
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let mut lines = head.lines();
    let status: u16 = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or("malformed HTTP status")?;
    let mut resp_headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            resp_headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }
    Ok((status, resp_headers, raw[split + 4..].to_vec()))
}

/// Signed webhooks with replay protection (RM-0685,
/// RM-1778): HMAC over `timestamp.body`, a replay window,
/// and receiver-side event-id dedupe.
pub fn webhook_signature(secret: &[u8], timestamp: u64, body: &[u8]) -> String {
    let mut msg = format!("{timestamp}.").into_bytes();
    msg.extend_from_slice(body);
    hmac_sha256_hex(secret, &msg)
}

pub fn deliver_webhook(
    addr: SocketAddr,
    secret: &[u8],
    event_id: &str,
    event: &str,
    payload: &Value,
    timestamp: u64,
) -> LfResult<u16> {
    ensure_loopback(addr)?;
    let body = serde_json::to_vec(&json!({"id": event_id, "event": event, "data": payload}))
        .map_err(|e| e.to_string())?;
    let headers = vec![
        (
            "X-RM-Signature".into(),
            format!(
                "t={timestamp},v1={}",
                webhook_signature(secret, timestamp, &body)
            ),
        ),
        ("X-RM-Event".into(), event.to_string()),
    ];
    let (status, _, _) = http_request(addr, "POST", "/webhooks", &headers, &body)?;
    Ok(status)
}

#[derive(Default)]
pub struct WebhookReceiver {
    seen: std::collections::BTreeSet<String>,
}

impl WebhookReceiver {
    pub fn new() -> Self {
        Self::default()
    }
    /// Verify signature, replay window, and dedupe. Returns
    /// the event name on first valid delivery.
    pub fn accept(
        &mut self,
        secret: &[u8],
        signature_header: &str,
        body: &[u8],
        now: u64,
        window_secs: u64,
    ) -> LfResult<String> {
        let mut t = None;
        let mut v1 = None;
        for part in signature_header.split(',') {
            if let Some(x) = part.strip_prefix("t=") {
                t = x.parse::<u64>().ok();
            }
            if let Some(x) = part.strip_prefix("v1=") {
                v1 = Some(x.to_string());
            }
        }
        let (t, v1) = match (t, v1) {
            (Some(t), Some(v1)) => (t, v1),
            _ => return err("malformed webhook signature header"),
        };
        if now.abs_diff(t) > window_secs {
            return err("webhook timestamp outside replay window");
        }
        if !ct_eq(&webhook_signature(secret, t, body), &v1) {
            return err("webhook signature mismatch");
        }
        let payload: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
        let id = payload["id"].as_str().ok_or("webhook missing id")?;
        if !self.seen.insert(id.to_string()) {
            return err("webhook replay: event id already delivered");
        }
        Ok(payload["event"].as_str().unwrap_or("").to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareGrant {
    pub scope: String,
    pub expires_at: u64,
    pub watermark: bool,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub name: String,
    pub state: String,
    pub artifact: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewRecord {
    pub id: String,
    pub state: String,
    pub artifact: String,
}

pub struct ServerConfig {
    pub token: String,
    pub secret: Vec<u8>,
    pub root: PathBuf,
    pub preview_frames: BTreeMap<u64, Vec<u8>>,
    pub reviews: Vec<ReviewRecord>,
    pub webhook_target: Option<SocketAddr>,
}

struct Upload {
    bucket: String,
    key: String,
    parts: BTreeMap<u32, Vec<u8>>,
}

struct ServerState {
    token: String,
    secret: Vec<u8>,
    objects: FsBackend,
    telemetry_sink: PathBuf,
    jobs: BTreeMap<String, JobRecord>,
    next_job: u64,
    shares: BTreeMap<String, ShareGrant>,
    next_share: u64,
    reviews: BTreeMap<String, ReviewRecord>,
    preview_frames: BTreeMap<u64, Vec<u8>>,
    webhook_target: Option<SocketAddr>,
    uploads: BTreeMap<String, Upload>,
    next_upload: u64,
    webhook_receiver: WebhookReceiver,
    received_webhooks: Vec<String>,
}

/// The loopback server. Binding a non-loopback address is
/// refused in the constructor; there is no TLS or internet
/// exposure claim.
pub struct LocalFirstServer {
    listener: TcpListener,
    state: Arc<Mutex<ServerState>>,
}

impl LocalFirstServer {
    pub fn bind(addr: SocketAddr, config: ServerConfig) -> LfResult<Self> {
        ensure_loopback(addr)?;
        std::fs::create_dir_all(&config.root).map_err(|e| e.to_string())?;
        let listener = TcpListener::bind(addr).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        Ok(Self {
            listener,
            state: Arc::new(Mutex::new(ServerState {
                token: config.token,
                secret: config.secret,
                objects: FsBackend::local(config.root.join("objects")),
                telemetry_sink: config.root.join("telemetry.jsonl"),
                jobs: BTreeMap::new(),
                next_job: 1,
                shares: BTreeMap::new(),
                next_share: 1,
                reviews: config
                    .reviews
                    .into_iter()
                    .map(|r| (r.id.clone(), r))
                    .collect(),
                preview_frames: config.preview_frames,
                webhook_target: config.webhook_target,
                uploads: BTreeMap::new(),
                next_upload: 1,
                webhook_receiver: WebhookReceiver::new(),
                received_webhooks: Vec::new(),
            })),
        })
    }

    pub fn addr(&self) -> SocketAddr {
        self.listener.local_addr().expect("bound listener")
    }

    /// Spawn the accept loop; returns a stop flag.
    pub fn spawn(self) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                match self.listener.accept() {
                    Ok((stream, peer)) => {
                        if !peer.ip().is_loopback() {
                            continue;
                        }
                        let state = self.state.clone();
                        std::thread::spawn(move || handle_conn(stream, state));
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        stop
    }
}

struct Request {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

fn parse_request(stream: &mut TcpStream) -> Option<Request> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .ok()?;
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    let head_end = loop {
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..n]);
        if raw.len() > 1_048_576 {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }
    let len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = raw[head_end..].to_vec();
    while body.len() < len {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&buf[..n]);
    }
    body.truncate(len);
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (
            p.to_string(),
            q.split('&')
                .filter(|s| !s.is_empty())
                .map(|pair| match pair.split_once('=') {
                    Some((k, v)) => (k.to_string(), v.to_string()),
                    None => (pair.to_string(), String::new()),
                })
                .collect(),
        ),
        None => (target, BTreeMap::new()),
    };
    Some(Request {
        method,
        path,
        query,
        headers,
        body,
    })
}

fn respond(stream: &mut TcpStream, status: u16, headers: &[(&str, String)], body: &[u8]) {
    let reason = match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        206 => "Partial Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        410 => "Gone",
        _ => "Error",
    };
    let mut head = format!("HTTP/1.1 {status} {reason}\r\nConnection: close\r\n");
    if !headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-length"))
    {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn respond_json(stream: &mut TcpStream, status: u16, value: &Value) {
    let body = serde_json::to_vec(value).unwrap_or_default();
    respond(
        stream,
        status,
        &[("Content-Type", "application/json".into())],
        &body,
    );
}

fn authed(state: &ServerState, req: &Request) -> bool {
    match req.headers.get("authorization") {
        Some(v) => v
            .strip_prefix("Bearer ")
            .map(|t| ct_eq(t, &state.token))
            .unwrap_or(false),
        None => false,
    }
}

fn origin_ok(req: &Request) -> bool {
    match req.headers.get("origin") {
        None => true,
        Some(origin) => {
            origin.contains("127.0.0.1") || origin.contains("localhost") || origin.contains("[::1]")
        }
    }
}

fn emit_webhook(state: &ServerState, event: &str, payload: Value) {
    if let Some(target) = state.webhook_target {
        // Off-thread: the state lock is held by the caller,
        // and the receiver may be this same server.
        let secret = state.secret.clone();
        let event = event.to_string();
        std::thread::spawn(move || {
            let id = format!("evt-{}-{}", event, now_secs());
            let _ = deliver_webhook(target, &secret, &id, &event, &payload, now_secs());
        });
    }
}

fn handle_conn(mut stream: TcpStream, state: Arc<Mutex<ServerState>>) {
    let Some(req) = parse_request(&mut stream) else {
        return;
    };
    if !origin_ok(&req) {
        respond_json(&mut stream, 403, &json!({"error": "origin refused"}));
        return;
    }
    let mut st = state.lock().expect("server state");
    route(&mut stream, &mut st, &req);
}

fn route(stream: &mut TcpStream, st: &mut ServerState, req: &Request) {
    let path = req.path.as_str();
    let method = req.method.as_str();

    // Telemetry / crash collector sink (consent asserted).
    if method == "POST" && (path == "/telemetry" || path == "/crash") {
        let payload: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        if payload["consent"] != json!(true) {
            respond_json(stream, 403, &json!({"error": "consent required"}));
            return;
        }
        let inner = if path == "/telemetry" {
            &payload["event"]
        } else {
            &payload["report"]
        };
        let text = inner.to_string();
        if assert_no_forbidden(inner).is_err() || text.contains('/') && path == "/crash" {
            respond_json(stream, 400, &json!({"error": "unredacted payload refused"}));
            return;
        }
        let line = format!("{}\n", json!({"kind": &path[1..], "data": inner}));
        let appended = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&st.telemetry_sink)
            .and_then(|mut f| f.write_all(line.as_bytes()));
        match appended {
            Ok(()) => respond_json(stream, 202, &json!({"accepted": true})),
            Err(e) => respond_json(stream, 500, &json!({"error": e.to_string()})),
        }
        return;
    }

    // Webhook receiver (signed, replay-protected).
    if method == "POST" && path == "/webhooks" {
        let sig = req
            .headers
            .get("x-rm-signature")
            .cloned()
            .unwrap_or_default();
        let secret = st.secret.clone();
        match st
            .webhook_receiver
            .accept(&secret, &sig, &req.body, now_secs(), 300)
        {
            Ok(event) => {
                st.received_webhooks.push(event.clone());
                respond_json(stream, 202, &json!({"accepted": event}));
            }
            Err(e) => respond_json(stream, 401, &json!({"error": e})),
        }
        return;
    }
    if method == "GET" && path == "/webhooks/received" && authed(st, req) {
        respond_json(stream, 200, &json!({"events": st.received_webhooks}));
        return;
    }

    // Share links: scoped, expiring, revocable, watermarked.
    if let Some(token) = path.strip_prefix("/share/") {
        if method == "GET" {
            let grant = st.shares.get(token).cloned();
            match grant {
                None => respond_json(stream, 404, &json!({"error": "unknown share"})),
                Some(g) if g.revoked => {
                    respond_json(stream, 410, &json!({"error": "share revoked"}))
                }
                Some(g) if now_secs() >= g.expires_at => {
                    respond_json(stream, 410, &json!({"error": "share expired"}))
                }
                Some(g) => match st.objects.get(&g.scope) {
                    Ok(mut bytes) => {
                        let mut headers = vec![("X-RM-Scope", g.scope.clone())];
                        if g.watermark {
                            bytes.extend_from_slice(b"\n-- watermark: rustmotion review --\n");
                            headers.push(("X-RM-Watermark", "rustmotion-review".into()));
                        }
                        respond(stream, 200, &headers, &bytes);
                    }
                    Err(_) => respond_json(stream, 404, &json!({"error": "artifact missing"})),
                },
            }
            return;
        }
    }

    // Everything below requires the bearer token
    // (authenticated private review / preview / API).
    if !authed(st, req) {
        respond_json(stream, 401, &json!({"error": "authentication required"}));
        return;
    }

    match (method, path) {
        ("GET", "/health") => respond_json(stream, 200, &json!({"ok": true, "loopback": true})),
        ("POST", "/api/shares") => {
            let payload: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let scope = payload["scope"].as_str().unwrap_or("").to_string();
            if valid_key(&scope).is_err() {
                respond_json(stream, 400, &json!({"error": "bad scope"}));
                return;
            }
            let ttl = payload["ttl_secs"].as_u64().unwrap_or(3600);
            let watermark = payload["watermark"].as_bool().unwrap_or(false);
            let n = st.next_share;
            st.next_share += 1;
            let expires_at = now_secs() + ttl;
            let token = hmac_sha256_hex(
                &st.secret,
                format!("share:{n}:{scope}:{expires_at}").as_bytes(),
            );
            st.shares.insert(
                token.clone(),
                ShareGrant {
                    scope,
                    expires_at,
                    watermark,
                    revoked: false,
                },
            );
            respond_json(
                stream,
                201,
                &json!({"token": token, "expires_at": expires_at}),
            );
        }
        ("POST", p) if p.starts_with("/api/shares/") && p.ends_with("/revoke") => {
            let token = &p["/api/shares/".len()..p.len() - "/revoke".len()];
            match st.shares.get_mut(token) {
                Some(g) => {
                    g.revoked = true;
                    respond_json(stream, 200, &json!({"revoked": true}));
                }
                None => respond_json(stream, 404, &json!({"error": "unknown share"})),
            }
        }
        // Stable HTTP job API (RM-0686, RM-1779).
        ("POST", "/api/jobs") => {
            let payload: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let id = format!("job-{}", st.next_job);
            st.next_job += 1;
            let job = JobRecord {
                id: id.clone(),
                name: payload["name"].as_str().unwrap_or("job").to_string(),
                state: "queued".into(),
                artifact: payload["artifact"].as_str().map(|s| s.to_string()),
            };
            st.jobs.insert(id, job.clone());
            respond_json(stream, 201, &serde_json::to_value(&job).unwrap_or_default());
        }
        ("GET", p) if p.starts_with("/api/jobs/") => {
            let id = &p["/api/jobs/".len()..];
            match st.jobs.get(id) {
                Some(job) => {
                    respond_json(stream, 200, &serde_json::to_value(job).unwrap_or_default())
                }
                None => respond_json(stream, 404, &json!({"error": "unknown job"})),
            }
        }
        ("POST", p) if p.starts_with("/api/jobs/") => {
            let rest = &p["/api/jobs/".len()..];
            let (id, action) = rest.split_once('/').unwrap_or((rest, ""));
            let new_state = match action {
                "cancel" => Some("cancelled"),
                "complete" => Some("completed"),
                _ => None,
            };
            match (st.jobs.get_mut(id), new_state) {
                (Some(job), Some(s)) => {
                    job.state = s.to_string();
                    let snapshot = job.clone();
                    respond_json(
                        stream,
                        200,
                        &serde_json::to_value(&snapshot).unwrap_or_default(),
                    );
                    emit_webhook(
                        st,
                        &format!("job.{s}"),
                        serde_json::to_value(&snapshot).unwrap_or_default(),
                    );
                }
                _ => respond_json(stream, 404, &json!({"error": "unknown job or action"})),
            }
        }
        ("GET", p) if p.starts_with("/api/artifacts/") => {
            let key = &p["/api/artifacts/".len()..];
            match st.objects.get(key) {
                Ok(bytes) => respond(stream, 200, &[("ETag", sha256_hex(&bytes))], &bytes),
                Err(_) => respond_json(stream, 404, &json!({"error": "unknown artifact"})),
            }
        }
        // Authenticated private review (RM-1675).
        ("GET", p) if p.starts_with("/review/") => {
            let id = &p["/review/".len()..];
            match st.reviews.get(id) {
                Some(r) => respond_json(stream, 200, &serde_json::to_value(r).unwrap_or_default()),
                None => respond_json(stream, 404, &json!({"error": "unknown review"})),
            }
        }
        ("POST", p) if p.starts_with("/review/") => {
            let rest = &p["/review/".len()..];
            let (id, action) = rest.split_once('/').unwrap_or((rest, ""));
            let new_state = match action {
                "approve" => Some("approved"),
                "request-changes" => Some("changes-requested"),
                _ => None,
            };
            match (st.reviews.get_mut(id), new_state) {
                (Some(r), Some(s)) => {
                    r.state = s.to_string();
                    let snapshot = r.clone();
                    respond_json(
                        stream,
                        200,
                        &serde_json::to_value(&snapshot).unwrap_or_default(),
                    );
                    emit_webhook(
                        st,
                        &format!("review.{s}"),
                        serde_json::to_value(&snapshot).unwrap_or_default(),
                    );
                }
                _ => respond_json(stream, 404, &json!({"error": "unknown review or action"})),
            }
        }
        // Remote preview clients (RM-0625) + browser review
        // page with no filesystem paths (RM-0626).
        ("GET", "/preview") => {
            let html = "<!doctype html><title>RustMotion preview</title>\
                <img src=\"/preview/stream\" alt=\"preview stream\">";
            respond(
                stream,
                200,
                &[("Content-Type", "text/html".into())],
                html.as_bytes(),
            );
        }
        ("GET", "/preview/stream") => {
            let mut body = Vec::new();
            for (n, frame) in &st.preview_frames {
                body.extend_from_slice(
                    format!(
                        "--rmframe\r\nContent-Type: image/png\r\nX-RM-Frame: {n}\r\nContent-Length: {}\r\n\r\n",
                        frame.len()
                    )
                    .as_bytes(),
                );
                body.extend_from_slice(frame);
                body.extend_from_slice(b"\r\n");
            }
            body.extend_from_slice(b"--rmframe--\r\n");
            respond(
                stream,
                200,
                &[(
                    "Content-Type",
                    "multipart/x-mixed-replace; boundary=rmframe".into(),
                )],
                &body,
            );
        }
        ("GET", p) if p.starts_with("/preview/frame/") => {
            let n: u64 = p["/preview/frame/".len()..].parse().unwrap_or(u64::MAX);
            match st.preview_frames.get(&n) {
                Some(frame) => respond(
                    stream,
                    200,
                    &[
                        ("Content-Type", "image/png".into()),
                        ("X-RM-Frame", n.to_string()),
                        ("ETag", sha256_hex(frame)),
                    ],
                    frame,
                ),
                None => respond_json(stream, 404, &json!({"error": "unknown frame"})),
            }
        }
        // Object store (range + ETag).
        ("PUT", p) if p.starts_with("/objects/") => {
            let key = &p["/objects/".len()..];
            match st.objects.put(key, &req.body) {
                Ok(meta) => respond_json(
                    stream,
                    201,
                    &serde_json::to_value(&meta).unwrap_or_default(),
                ),
                Err(e) => respond_json(stream, 400, &json!({"error": e})),
            }
        }
        ("GET", "/objects") => {
            let prefix = req.query.get("prefix").cloned().unwrap_or_default();
            match st.objects.list(&prefix) {
                Ok(metas) => respond_json(
                    stream,
                    200,
                    &serde_json::to_value(&metas).unwrap_or_default(),
                ),
                Err(e) => respond_json(stream, 500, &json!({"error": e})),
            }
        }
        ("GET", p) if p.starts_with("/objects/") => {
            let key = &p["/objects/".len()..];
            match st.objects.get(key) {
                Ok(bytes) => {
                    if let Some(range) = req.headers.get("range") {
                        let parsed = range
                            .strip_prefix("bytes=")
                            .and_then(|r| r.split_once('-'))
                            .and_then(|(a, b)| {
                                Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?))
                            });
                        match parsed.and_then(|(a, b)| slice_range(&bytes, a, b).ok()) {
                            Some(slice) => respond(
                                stream,
                                206,
                                &[
                                    ("ETag", sha256_hex(&bytes)),
                                    (
                                        "Content-Range",
                                        format!(
                                            "bytes {}-{}/{}",
                                            parsed.map(|p| p.0).unwrap_or(0),
                                            parsed.map(|p| p.0).unwrap_or(0) + slice.len() as u64
                                                - 1,
                                            bytes.len()
                                        ),
                                    ),
                                ],
                                &slice,
                            ),
                            None => respond_json(stream, 400, &json!({"error": "bad range"})),
                        }
                    } else {
                        respond(stream, 200, &[("ETag", sha256_hex(&bytes))], &bytes);
                    }
                }
                Err(_) => respond_json(stream, 404, &json!({"error": "unknown object"})),
            }
        }
        ("HEAD", p) if p.starts_with("/objects/") => {
            let key = &p["/objects/".len()..];
            match st.objects.head(key) {
                Ok(meta) => respond(
                    stream,
                    200,
                    &[
                        ("ETag", meta.etag),
                        ("Content-Length", meta.size.to_string()),
                    ],
                    &[],
                ),
                Err(_) => respond_json(stream, 404, &json!({"error": "unknown object"})),
            }
        }
        // S3-shaped multipart (loopback only; not AWS S3).
        _ if path.starts_with("/s3/") => route_s3(stream, st, req),
        _ => respond_json(stream, 404, &json!({"error": "unknown route"})),
    }
}

fn route_s3(stream: &mut TcpStream, st: &mut ServerState, req: &Request) {
    let rest = &req.path["/s3/".len()..];
    let Some((bucket, key)) = rest.split_once('/') else {
        respond_json(
            stream,
            400,
            &json!({"error": "expected /s3/{bucket}/{key}"}),
        );
        return;
    };
    match req.method.as_str() {
        "POST" if req.query.contains_key("uploads") => {
            let id = format!("upload-{}", st.next_upload);
            st.next_upload += 1;
            st.uploads.insert(
                id.clone(),
                Upload {
                    bucket: bucket.to_string(),
                    key: key.to_string(),
                    parts: BTreeMap::new(),
                },
            );
            respond_json(stream, 200, &json!({"upload_id": id}));
        }
        "PUT" => {
            let (Some(part), Some(upload_id)) = (
                req.query
                    .get("partNumber")
                    .and_then(|v| v.parse::<u32>().ok()),
                req.query.get("uploadId").cloned(),
            ) else {
                respond_json(
                    stream,
                    400,
                    &json!({"error": "partNumber/uploadId required"}),
                );
                return;
            };
            // Server-side per-part checksum validation.
            if let Some(want) = req.headers.get("x-amz-checksum-sha256") {
                if sha256_hex(&req.body) != *want {
                    respond_json(stream, 400, &json!({"error": "part checksum mismatch"}));
                    return;
                }
            }
            match st.uploads.get_mut(&upload_id) {
                Some(upload) => {
                    upload.parts.insert(part, req.body.clone());
                    respond_json(stream, 200, &json!({"part": part}));
                }
                None => respond_json(stream, 404, &json!({"error": "unknown upload"})),
            }
        }
        "POST" => {
            let Some(upload_id) = req.query.get("uploadId").cloned() else {
                respond_json(stream, 400, &json!({"error": "uploadId required"}));
                return;
            };
            let payload: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let Some(upload) = st.uploads.remove(&upload_id) else {
                respond_json(stream, 404, &json!({"error": "unknown upload"}));
                return;
            };
            let mut bytes = Vec::new();
            let mut complete = true;
            if let Some(parts) = payload["parts"].as_array() {
                for p in parts {
                    match p.as_u64().and_then(|n| upload.parts.get(&(n as u32))) {
                        Some(part) => bytes.extend_from_slice(part),
                        None => complete = false,
                    }
                }
            } else {
                complete = false;
            }
            // Server-side total checksum validation.
            if !complete || payload["sha256"].as_str() != Some(sha256_hex(&bytes).as_str()) {
                respond_json(
                    stream,
                    400,
                    &json!({"error": "multipart incomplete or checksum mismatch"}),
                );
                return;
            }
            let object_key = format!("{}/{}", upload.bucket, upload.key);
            match st.objects.put(&object_key, &bytes) {
                Ok(meta) => respond_json(
                    stream,
                    200,
                    &serde_json::to_value(&meta).unwrap_or_default(),
                ),
                Err(e) => respond_json(stream, 500, &json!({"error": e})),
            }
        }
        "DELETE" => {
            if let Some(upload_id) = req.query.get("uploadId") {
                st.uploads.remove(upload_id);
            }
            respond_json(stream, 200, &json!({"aborted": true}));
        }
        _ => respond_json(
            stream,
            400,
            &json!({"error": "unsupported s3-shaped operation"}),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rm-local-first-{tag}-{}-{}",
            std::process::id(),
            now_secs()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn start_server(tag: &str) -> (SocketAddr, Arc<AtomicBool>, PathBuf) {
        start_server_cfg(tag, None)
    }

    fn start_server_cfg(
        tag: &str,
        webhook_target: Option<SocketAddr>,
    ) -> (SocketAddr, Arc<AtomicBool>, PathBuf) {
        let root = tempdir(tag);
        let mut frames = BTreeMap::new();
        frames.insert(0u64, b"frame-zero".to_vec());
        frames.insert(1u64, b"frame-one!".to_vec());
        let server = LocalFirstServer::bind(
            "127.0.0.1:0".parse().unwrap(),
            ServerConfig {
                token: "test-token".into(),
                secret: b"test-secret".to_vec(),
                root: root.clone(),
                preview_frames: frames,
                reviews: vec![ReviewRecord {
                    id: "rev-1".into(),
                    state: "pending".into(),
                    artifact: "renders/a.mp4".into(),
                }],
                webhook_target,
            },
        )
        .unwrap();
        let addr = server.addr();
        (addr, server.spawn(), root)
    }

    fn auth() -> Vec<(String, String)> {
        vec![("Authorization".into(), "Bearer test-token".into())]
    }

    #[test]
    fn non_loopback_refused_everywhere() {
        let remote: SocketAddr = "203.0.113.10:443".parse().unwrap();
        assert!(ensure_loopback(remote).is_err());
        assert!(http_request(remote, "GET", "/", &[], &[]).is_err());
        assert!(LoopbackHttpBackend::new(remote, "t").is_err());
        assert!(multipart_put(remote, "t", "b", "k", b"x", 1).is_err());
        assert!(deliver_webhook(remote, b"s", "1", "e", &json!({}), 0).is_err());
        let root = tempdir("bind");
        assert!(LocalFirstServer::bind(
            "0.0.0.0:0".parse().unwrap(),
            ServerConfig {
                token: "t".into(),
                secret: b"s".to_vec(),
                root,
                preview_frames: BTreeMap::new(),
                reviews: vec![],
                webhook_target: None,
            },
        )
        .is_err());
    }

    #[test]
    fn telemetry_consent_gate_and_collector() {
        let (addr, stop, root) = start_server("telemetry");
        let event = TelemetryEvent::new("render_export", 3, "0.1.0").unwrap();
        // Default consent is off: nothing sent.
        assert!(send_telemetry(Consent::default(), addr, &event).is_err());
        let store = ConsentStore::new(root.join("consent.json"));
        assert_eq!(store.load(), Consent::default());
        store
            .save(Consent {
                telemetry: true,
                crash: false,
            })
            .unwrap();
        send_telemetry(store.load(), addr, &event).unwrap();
        // Revoke stops sends again.
        store.save(Consent::default()).unwrap();
        assert!(send_telemetry(store.load(), addr, &event).is_err());
        let sink = std::fs::read_to_string(root.join("telemetry.jsonl")).unwrap();
        assert_eq!(sink.lines().count(), 1);
        assert!(sink.contains("render_export"));
        assert!(!sink.contains("scene"));
        // Feature names cannot smuggle text or paths.
        assert!(TelemetryEvent::new("my scene title", 1, "0.1.0").is_err());
        assert!(TelemetryEvent::new("/home/user/x", 1, "0.1.0").is_err());
        stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn crash_report_redaction_asserted() {
        let (addr, stop, root) = start_server("crash");
        let report = CrashReport::redact(
            "panic",
            &[
                "rm_render::pipeline::draw /home/user/project/scene.ron:42:7",
                "rm_core::scene::load C:\\Users\\name\\secret.ron:9",
                "main user@example.com",
            ],
            "0.1.0",
        )
        .unwrap();
        let text = serde_json::to_string(&report).unwrap();
        assert!(!text.contains('/'), "{text}");
        assert!(!text.contains("user"), "{text}");
        assert!(!text.contains('@'), "{text}");
        assert_eq!(report.frames[0], "rm_render::pipeline::draw");
        assert!(send_crash(Consent::default(), addr, &report).is_err());
        send_crash(
            Consent {
                telemetry: false,
                crash: true,
            },
            addr,
            &report,
        )
        .unwrap();
        let sink = std::fs::read_to_string(root.join("telemetry.jsonl")).unwrap();
        assert!(sink.contains("\"crash\""));
        assert!(!sink.contains("/home"));
        stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn artifact_backends_one_interface() {
        let (addr, stop, root) = start_server("objects");
        let backends: Vec<Box<dyn ArtifactBackend>> = vec![
            Box::new(FsBackend::local(root.join("local"))),
            Box::new(FsBackend::network_fs(root.join("netfs"))),
            Box::new(LoopbackHttpBackend::new(addr, "test-token").unwrap()),
        ];
        let payload = b"0123456789abcdef".repeat(64);
        for backend in &backends {
            let meta = backend.put("renders/frame.bin", &payload).unwrap();
            assert_eq!(meta.etag, sha256_hex(&payload), "{}", backend.kind());
            assert_eq!(backend.head("renders/frame.bin").unwrap(), meta);
            assert_eq!(backend.get("renders/frame.bin").unwrap(), payload);
            assert_eq!(
                backend.get_range("renders/frame.bin", 10, 19).unwrap(),
                &payload[10..20]
            );
            let listed = backend.list("renders/").unwrap();
            assert_eq!(listed.len(), 1, "{}", backend.kind());
            let mut streamed = Vec::new();
            let n =
                stream_object(backend.as_ref(), "renders/frame.bin", 100, &mut streamed).unwrap();
            assert_eq!(n, payload.len() as u64);
            assert_eq!(streamed, payload);
            assert!(backend.put("../escape", b"x").is_err());
        }
        stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn s3_shaped_multipart_with_checksum_validation() {
        let (addr, stop, _root) = start_server("multipart");
        let payload: Vec<u8> = (0..10_000u32).map(|i| (i % 251) as u8).collect();
        let meta =
            multipart_put(addr, "test-token", "artifacts", "big.bin", &payload, 1024).unwrap();
        assert_eq!(meta.key, "artifacts/big.bin");
        assert_eq!(meta.etag, sha256_hex(&payload));
        let backend = LoopbackHttpBackend::new(addr, "test-token").unwrap();
        assert_eq!(backend.get("artifacts/big.bin").unwrap(), payload);
        // A part with a lying checksum is refused server-side.
        let (status, _, body) =
            http_request(addr, "POST", "/s3/artifacts/x.bin?uploads", &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        let upload_id = serde_json::from_slice::<Value>(&body).unwrap()["upload_id"]
            .as_str()
            .unwrap()
            .to_string();
        let mut headers = auth();
        headers.push(("x-amz-checksum-sha256".into(), "0".repeat(64)));
        let (status, _, _) = http_request(
            addr,
            "PUT",
            &format!("/s3/artifacts/x.bin?partNumber=1&uploadId={upload_id}"),
            &headers,
            b"hello",
        )
        .unwrap();
        assert_eq!(status, 400);
        stop.store(true, Ordering::SeqCst);
    }

    struct FlakyBackend {
        inner: FsBackend,
        failures_left: Mutex<u32>,
    }
    impl ArtifactBackend for FlakyBackend {
        fn kind(&self) -> &'static str {
            "flaky-test"
        }
        fn put(&self, key: &str, bytes: &[u8]) -> LfResult<ObjectMeta> {
            self.inner.put(key, bytes)
        }
        fn get(&self, key: &str) -> LfResult<Vec<u8>> {
            self.inner.get(key)
        }
        fn get_range(&self, key: &str, start: u64, end: u64) -> LfResult<Vec<u8>> {
            let mut left = self.failures_left.lock().unwrap();
            if *left > 0 {
                *left -= 1;
                return err("simulated drop");
            }
            self.inner.get_range(key, start, end)
        }
        fn head(&self, key: &str) -> LfResult<ObjectMeta> {
            self.inner.head(key)
        }
        fn list(&self, prefix: &str) -> LfResult<Vec<ObjectMeta>> {
            self.inner.list(prefix)
        }
    }

    #[test]
    fn download_retry_resume_cache_and_trust() {
        let root = tempdir("download");
        let source = FsBackend::local(root.join("src"));
        let payload = b"resume-me-please".repeat(100);
        source.put("asset.bin", &payload).unwrap();
        let flaky = FlakyBackend {
            inner: FsBackend::local(root.join("src")),
            failures_left: Mutex::new(2),
        };
        let dest = root.join("out/asset.bin");
        // Pre-seed a partial .part: resume must continue it.
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(dest.with_extension("part"), &payload[..500]).unwrap();
        let (n, cache_hit) = download_resumable(&flaky, "asset.bin", &dest, 256, 3).unwrap();
        assert_eq!(n, payload.len() as u64);
        assert!(!cache_hit);
        assert_eq!(std::fs::read(&dest).unwrap(), payload);
        // Second run is a verified cache hit.
        let (_, cache_hit) = download_resumable(&flaky, "asset.bin", &dest, 256, 3).unwrap();
        assert!(cache_hit);
        // Trust states for remote import.
        let dest2 = root.join("out2/asset.bin");
        assert_eq!(
            import_remote(&source, "asset.bin", Some(&sha256_hex(&payload)), &dest2).unwrap(),
            TrustState::Verified
        );
        assert_eq!(
            import_remote(&source, "asset.bin", Some(&"0".repeat(64)), &dest2).unwrap(),
            TrustState::Rejected
        );
        assert_eq!(
            import_remote(&source, "asset.bin", None, &dest2).unwrap(),
            TrustState::Unverified
        );
    }

    #[test]
    fn asset_source_adapters() {
        let (addr, stop, root) = start_server("sources");
        std::fs::create_dir_all(root.join("folder")).unwrap();
        std::fs::write(root.join("folder/a.txt"), b"folder-asset").unwrap();
        let folder = AssetSource::LocalFolder(root.join("folder"));
        assert_eq!(folder.resolve("a.txt").unwrap(), b"folder-asset");

        std::fs::create_dir_all(root.join("bundle")).unwrap();
        std::fs::write(root.join("bundle/b.txt"), b"bundle-asset").unwrap();
        std::fs::write(
            root.join("bundle/bundle.json"),
            json!({"assets": {"b.txt": sha256_hex(b"bundle-asset")}}).to_string(),
        )
        .unwrap();
        let bundle = AssetSource::ProjectBundle(root.join("bundle"));
        assert_eq!(bundle.resolve("b.txt").unwrap(), b"bundle-asset");
        std::fs::write(root.join("bundle/b.txt"), b"tampered").unwrap();
        assert!(bundle.resolve("b.txt").is_err());

        let backend = LoopbackHttpBackend::new(addr, "test-token").unwrap();
        backend.put("c.txt", b"object-asset").unwrap();
        let object = AssetSource::LoopbackObject(backend);
        assert_eq!(object.resolve("c.txt").unwrap(), b"object-asset");
        assert!(folder.resolve("../escape").is_err());
        stop.store(true, Ordering::SeqCst);
    }

    fn fixture_package(root: &Path, state: ModerationState) -> SignedIndex {
        let pkg = root.join("pkg");
        std::fs::create_dir_all(&pkg).unwrap();
        let preset = br#"{"character":{"name":"hero","color":"teal"}}"#;
        std::fs::write(pkg.join("preset.json"), preset).unwrap();
        let manifest = PackageManifest {
            name: "hero-preset".into(),
            version: "1.2.0".into(),
            kind: "character-preset".into(),
            license: "CC-BY-4.0".into(),
            min_engine: "0.1.0".into(),
            max_engine: "1.0.0".into(),
            files: vec![PackageFile {
                path: "preset.json".into(),
                sha256: sha256_hex(preset),
            }],
        };
        sign_index(
            CatalogIndex {
                format: 1,
                entries: vec![CatalogEntry {
                    manifest,
                    publisher: "local-publisher".into(),
                    state,
                    source_dir: pkg.to_string_lossy().to_string(),
                }],
            },
            b"catalog-key",
        )
        .unwrap()
    }

    #[test]
    fn marketplace_signed_index_install_and_moderation() {
        let root = tempdir("market");
        let signed = fixture_package(&root, ModerationState::Approved);
        verify_index(&signed, b"catalog-key").unwrap();
        assert!(verify_index(&signed, b"wrong-key").is_err());
        let mut tampered = signed.clone();
        tampered.index.entries[0].manifest.license = "Proprietary".into();
        assert!(verify_index(&tampered, b"catalog-key").is_err());

        let log = root.join("analytics.jsonl");
        let dest = install_from_index(
            &signed,
            b"catalog-key",
            "hero-preset",
            "0.1.0",
            &root.join("installed"),
            Some(&log),
        )
        .unwrap();
        assert!(dest.join("preset.json").exists());
        // Analytics: counts only, no identity fields.
        let summary = analytics_summary(&log).unwrap();
        assert_eq!(summary["hero-preset"], 1);
        let raw = std::fs::read_to_string(&log).unwrap();
        for forbidden in ["user", "host", "path"] {
            assert!(!raw.contains(forbidden), "{raw}");
        }
        // Incompatible engine refused.
        assert!(install_from_index(
            &signed,
            b"catalog-key",
            "hero-preset",
            "2.0.0",
            &root.join("installed2"),
            None,
        )
        .is_err());
        // Unapproved packages never install.
        let pending = fixture_package(&root, ModerationState::Pending);
        assert!(install_from_index(
            &pending,
            b"catalog-key",
            "hero-preset",
            "0.1.0",
            &root.join("installed3"),
            None,
        )
        .is_err());
        // Moderation state machine.
        assert_eq!(
            moderation_transition(ModerationState::Pending, "approve").unwrap(),
            ModerationState::Approved
        );
        assert!(moderation_transition(ModerationState::Rejected, "approve").is_err());
        assert!(moderation_transition(ModerationState::Approved, "reject").is_err());
    }

    #[test]
    fn marketplace_conformance_suite_catches_bad_packages() {
        let root = tempdir("conformance");
        let signed = fixture_package(&root, ModerationState::Approved);
        let manifest = &signed.index.entries[0].manifest;
        let pkg = Path::new(&signed.index.entries[0].source_dir);
        let checks = run_conformance(manifest, pkg);
        assert!(conformance_passes(&checks), "{checks:?}");
        let mut bad = manifest.clone();
        bad.license = "All-Rights-Reserved".into();
        bad.version = "not-semver".into();
        let checks = run_conformance(&bad, pkg);
        assert!(!conformance_passes(&checks));
        assert!(checks
            .iter()
            .any(|c| c.name == "license-spdx-allowlist" && !c.pass));
        assert!(checks.iter().any(|c| c.name == "semver" && !c.pass));
    }

    #[test]
    fn share_links_expiry_scope_revocation_watermark() {
        let (addr, stop, _root) = start_server("share");
        let backend = LoopbackHttpBackend::new(addr, "test-token").unwrap();
        backend.put("renders/a.mp4", b"video-bytes").unwrap();
        let make_share = |ttl: u64, watermark: bool| -> String {
            let body = serde_json::to_vec(
                &json!({"scope": "renders/a.mp4", "ttl_secs": ttl, "watermark": watermark}),
            )
            .unwrap();
            let (status, _, resp) =
                http_request(addr, "POST", "/api/shares", &auth(), &body).unwrap();
            assert_eq!(status, 201);
            serde_json::from_slice::<Value>(&resp).unwrap()["token"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let token = make_share(3600, true);
        let (status, headers, body) =
            http_request(addr, "GET", &format!("/share/{token}"), &[], &[]).unwrap();
        assert_eq!(status, 200);
        assert_eq!(headers["x-rm-watermark"], "rustmotion-review");
        assert!(String::from_utf8_lossy(&body).contains("watermark"));
        // Expired share (ttl 0) is gone.
        let expired = make_share(0, false);
        let (status, _, _) =
            http_request(addr, "GET", &format!("/share/{expired}"), &[], &[]).unwrap();
        assert_eq!(status, 410);
        // Revocation kills a live share.
        let (status, _, _) = http_request(
            addr,
            "POST",
            &format!("/api/shares/{token}/revoke"),
            &auth(),
            &[],
        )
        .unwrap();
        assert_eq!(status, 200);
        let (status, _, _) =
            http_request(addr, "GET", &format!("/share/{token}"), &[], &[]).unwrap();
        assert_eq!(status, 410);
        // Unknown token, and share creation needs auth.
        let (status, _, _) = http_request(addr, "GET", "/share/nope", &[], &[]).unwrap();
        assert_eq!(status, 404);
        let (status, _, _) = http_request(addr, "POST", "/api/shares", &[], b"{}").unwrap();
        assert_eq!(status, 401);
        stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn job_api_review_preview_and_auth() {
        let (addr, stop, _root) = start_server("api");
        // Unauthenticated access refused (private review).
        let (status, _, _) = http_request(addr, "GET", "/review/rev-1", &[], &[]).unwrap();
        assert_eq!(status, 401);
        let (status, _, _) = http_request(addr, "GET", "/preview/frame/0", &[], &[]).unwrap();
        assert_eq!(status, 401);
        // Foreign Origin refused even with a token.
        let mut headers = auth();
        headers.push(("Origin".into(), "https://evil.example".into()));
        let (status, _, _) = http_request(addr, "GET", "/health", &headers, &[]).unwrap();
        assert_eq!(status, 403);

        let body =
            serde_json::to_vec(&json!({"name": "render-a", "artifact": "renders/a.mp4"})).unwrap();
        let (status, _, resp) = http_request(addr, "POST", "/api/jobs", &auth(), &body).unwrap();
        assert_eq!(status, 201);
        let job: Value = serde_json::from_slice(&resp).unwrap();
        assert_eq!(job["state"], "queued");
        let id = job["id"].as_str().unwrap().to_string();
        let (status, _, resp) =
            http_request(addr, "GET", &format!("/api/jobs/{id}"), &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&resp).unwrap()["name"],
            "render-a"
        );
        let (status, _, resp) = http_request(
            addr,
            "POST",
            &format!("/api/jobs/{id}/cancel"),
            &auth(),
            &[],
        )
        .unwrap();
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&resp).unwrap()["state"],
            "cancelled"
        );

        let (status, _, resp) =
            http_request(addr, "POST", "/review/rev-1/approve", &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&resp).unwrap()["state"],
            "approved"
        );

        // Preview frame + stream + browser page without paths.
        let (status, headers, body) =
            http_request(addr, "GET", "/preview/frame/1", &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, b"frame-one!");
        assert_eq!(headers["etag"], sha256_hex(b"frame-one!"));
        let (status, _, body) = http_request(addr, "GET", "/preview/stream", &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("frame-zero") && text.contains("frame-one!"));
        let (status, _, body) = http_request(addr, "GET", "/preview", &auth(), &[]).unwrap();
        assert_eq!(status, 200);
        let html = String::from_utf8_lossy(&body);
        assert!(
            !html.contains("/home") && !html.contains("file://"),
            "{html}"
        );
        stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn webhooks_signed_replay_protected_and_emitted() {
        // Receiver-side verification, unit level.
        let mut receiver = WebhookReceiver::new();
        let body = serde_json::to_vec(&json!({"id": "e1", "event": "job.completed"})).unwrap();
        let sig = format!("t=1000,v1={}", webhook_signature(b"secret", 1000, &body));
        assert_eq!(
            receiver.accept(b"secret", &sig, &body, 1100, 300).unwrap(),
            "job.completed"
        );
        // Replay of the same event id refused.
        assert!(receiver.accept(b"secret", &sig, &body, 1100, 300).is_err());
        // Stale timestamp refused.
        let body2 = serde_json::to_vec(&json!({"id": "e2", "event": "job.completed"})).unwrap();
        let sig2 = format!("t=1000,v1={}", webhook_signature(b"secret", 1000, &body2));
        assert!(receiver
            .accept(b"secret", &sig2, &body2, 2000, 300)
            .is_err());
        // Forged signature refused.
        assert!(receiver.accept(b"wrong", &sig2, &body2, 1100, 300).is_err());

        // End to end: job completion emits to a loopback
        // receiver server, which verifies and records it.
        let (recv_addr, recv_stop, _r) = start_server("webhook-recv");
        let (addr, stop, _root) = start_server_cfg("webhook-src", Some(recv_addr));
        let body = serde_json::to_vec(&json!({"name": "render-b"})).unwrap();
        let (_, _, resp) = http_request(addr, "POST", "/api/jobs", &auth(), &body).unwrap();
        let id = serde_json::from_slice::<Value>(&resp).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let (status, _, _) = http_request(
            addr,
            "POST",
            &format!("/api/jobs/{id}/complete"),
            &auth(),
            &[],
        )
        .unwrap();
        assert_eq!(status, 200);
        let mut events = Vec::new();
        for _ in 0..50 {
            let (_, _, resp) =
                http_request(recv_addr, "GET", "/webhooks/received", &auth(), &[]).unwrap();
            events = serde_json::from_slice::<Value>(&resp).unwrap()["events"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if !events.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(events, vec![json!("job.completed")]);
        stop.store(true, Ordering::SeqCst);
        recv_stop.store(true, Ordering::SeqCst);
    }

    #[test]
    fn offline_versioned_docs_bundle_and_search() {
        let root = tempdir("docs");
        let docs = root.join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::write(
            docs.join("guide.md"),
            "# Guide\nRender frames deterministically. See [API](api.md) and [Gone](gone.md).\n",
        )
        .unwrap();
        std::fs::write(
            docs.join("api.md"),
            "# API\nThe job api submits render jobs. Back to [Guide](guide.md).\n",
        )
        .unwrap();
        let out = root.join("bundle");
        let bundle = build_docs_bundle(&docs, &out, "0.1.0").unwrap();
        assert_eq!(bundle.pages.len(), 2);
        assert_eq!(bundle.broken_links, vec!["guide -> gone".to_string()]);
        assert!(out.join("0.1.0/guide.md").exists());
        assert!(out.join("0.1.0/index.json").exists());
        let versions: Vec<String> =
            serde_json::from_str(&std::fs::read_to_string(out.join("versions.json")).unwrap())
                .unwrap();
        assert_eq!(versions, vec!["0.1.0".to_string()]);
        assert_eq!(
            search_docs(&out.join("0.1.0"), "render").unwrap(),
            vec!["api".to_string(), "guide".to_string()]
        );
        assert_eq!(
            search_docs(&out.join("0.1.0"), "deterministically").unwrap(),
            vec!["guide".to_string()]
        );
        assert!(search_docs(&out.join("0.1.0"), "nonexistent")
            .unwrap()
            .is_empty());
        assert!(build_docs_bundle(&docs, &out, "not-semver").is_err());
    }

    #[test]
    fn hmac_matches_rfc4231_vector() {
        // RFC 4231 test case 1.
        assert_eq!(
            hmac_sha256_hex(&[0x0b; 20], b"Hi There"),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }
}
