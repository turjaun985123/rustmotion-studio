//! Write-all domain F, part 2: F05 embed/player, F06 browser
//! editor, F07 asset delivery, F08 storage/caching
//! (RM-7201..7400). New file only, unwired; integrator
//! declares `pub mod write_f_player;`. Pure injected-input
//! logic extending `pack_player` / `pack_embed` /
//! `pack_assets`. Code-exists, unverified (write-only phase;
//! no local build, no CI, no counting). Host proof owed:
//! embeddable demo in a real page, editor acceptance flow,
//! HTTP/CDN integration, OPFS/IndexedDB lifecycle in browser.

use crate::pack_api::fixture_hash;
use std::collections::BTreeMap;

// ----------------------------------------------------------------
// F05 Embed / player (RM-7201..7250)
// ----------------------------------------------------------------

/// Embed handshake state machine (D04/D14): the iframe
/// announces ready with a nonce, the host must echo that
/// exact nonce from an allowlisted origin before any command
/// is accepted; nonce rotation invalidates the old one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandshakeState {
    AwaitingReady,
    AwaitingEcho { nonce: String },
    Established { origin: String },
    Rejected { code: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedHandshake {
    pub state: HandshakeState,
    pub allowed_origins: Vec<String>,
}

impl EmbedHandshake {
    pub fn new(allowed_origins: Vec<String>) -> EmbedHandshake {
        EmbedHandshake {
            state: HandshakeState::AwaitingReady,
            allowed_origins,
        }
    }

    pub fn on_ready(&mut self, nonce: &str) -> Result<(), &'static str> {
        if nonce.len() < 16 {
            self.state = HandshakeState::Rejected {
                code: "wf_embed_nonce_short",
            };
            return Err("wf_embed_nonce_short");
        }
        self.state = HandshakeState::AwaitingEcho {
            nonce: nonce.to_string(),
        };
        Ok(())
    }

    pub fn on_echo(&mut self, origin: &str, nonce: &str) -> Result<(), &'static str> {
        let expected = match &self.state {
            HandshakeState::AwaitingEcho { nonce } => nonce.clone(),
            _ => return Err("wf_embed_echo_out_of_order"),
        };
        if !self.allowed_origins.iter().any(|o| o == origin) {
            self.state = HandshakeState::Rejected {
                code: "wf_embed_origin_denied",
            };
            return Err("wf_embed_origin_denied");
        }
        if nonce != expected {
            self.state = HandshakeState::Rejected {
                code: "wf_embed_nonce_mismatch",
            };
            return Err("wf_embed_nonce_mismatch");
        }
        self.state = HandshakeState::Established {
            origin: origin.to_string(),
        };
        Ok(())
    }

    pub fn accepts_commands(&self) -> bool {
        matches!(self.state, HandshakeState::Established { .. })
    }

    /// Rotate the nonce (D14): established sessions must
    /// re-handshake; in-flight commands are refused.
    pub fn rotate(&mut self, new_nonce: &str) -> Result<(), &'static str> {
        self.state = HandshakeState::AwaitingReady;
        self.on_ready(new_nonce)
    }
}

/// Playlist queue (D04/D28 preset): advance, previous,
/// repeat modes, deterministic shuffle from a seed (D11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub items: Vec<String>,
    pub index: usize,
    pub repeat: RepeatMode,
}

impl Playlist {
    pub fn current(&self) -> Option<&str> {
        self.items.get(self.index).map(|s| s.as_str())
    }

    pub fn advance(&mut self) -> Option<&str> {
        if self.items.is_empty() {
            return None;
        }
        match self.repeat {
            RepeatMode::One => self.current(),
            RepeatMode::All => {
                self.index = (self.index + 1) % self.items.len();
                self.current()
            }
            RepeatMode::Off => {
                if self.index + 1 >= self.items.len() {
                    None
                } else {
                    self.index += 1;
                    self.current()
                }
            }
        }
    }

    pub fn previous(&mut self) -> Option<&str> {
        if self.index == 0 {
            return self.current();
        }
        self.index -= 1;
        self.current()
    }

    /// Seeded shuffle (xorshift64*): same seed, same order on
    /// every host; current item stays current.
    pub fn shuffle(&mut self, seed: u64) {
        if self.items.len() < 2 {
            return;
        }
        let current = self.current().map(|s| s.to_string());
        let mut state = if seed == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            seed
        };
        for i in (1..self.items.len()).rev() {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let rand = state.wrapping_mul(0x2545_f491_4f6c_dd1d);
            let j = (rand % (i as u64 + 1)) as usize;
            self.items.swap(i, j);
        }
        if let Some(cur) = current {
            if let Some(pos) = self.items.iter().position(|x| *x == cur) {
                self.index = pos;
            }
        }
    }
}

/// Caption track selection (D17-adjacent, D08): exact lang,
/// then language prefix, then forced track, then default;
/// Bangla (`bn`) never silently falls back to English when a
/// Bangla track exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptionTrack {
    pub lang: String,
    pub label: String,
    pub forced: bool,
    pub is_default: bool,
}

pub fn select_caption_track<'a>(
    tracks: &'a [CaptionTrack],
    preferred: &[&str],
) -> Option<&'a CaptionTrack> {
    for want in preferred {
        if let Some(t) = tracks.iter().find(|t| t.lang.eq_ignore_ascii_case(want)) {
            return Some(t);
        }
        let prefix = want.split('-').next().unwrap_or(want);
        if let Some(t) = tracks
            .iter()
            .find(|t| t.lang.split('-').next().unwrap_or("") == prefix)
        {
            return Some(t);
        }
    }
    tracks
        .iter()
        .find(|t| t.forced)
        .or_else(|| tracks.iter().find(|t| t.is_default))
        .or_else(|| tracks.first())
}

/// Fullscreen / picture-in-picture plan (D30): what the host
/// must request, and the named fallback when the embed
/// sandbox forbids it.
pub fn presentation_plan(
    want_fullscreen: bool,
    want_pip: bool,
    allow_fullscreen: bool,
    pip_supported: bool,
) -> Vec<&'static str> {
    let mut steps = Vec::new();
    if want_fullscreen {
        if allow_fullscreen {
            steps.push("request_fullscreen_on_player_element");
        } else {
            steps.push("fullscreen_blocked_by_embed_allow_named");
            steps.push("offer_open_in_new_tab");
        }
    }
    if want_pip {
        if pip_supported {
            steps.push("request_picture_in_picture");
        } else {
            steps.push("pip_unsupported_named");
        }
    }
    if steps.is_empty() {
        steps.push("inline_playback");
    }
    steps
}

/// Resume-position store model (D18/D39): positions are kept
/// per scene hash, expire, and a finished scene restarts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResumeStore {
    pub entries: BTreeMap<String, (u64, u64)>, // scene -> (position_ms, saved_at_ms)
}

impl ResumeStore {
    pub fn save(&mut self, scene: &str, position_ms: u64, now_ms: u64) {
        self.entries
            .insert(scene.to_string(), (position_ms, now_ms));
    }

    pub fn resume_position(
        &self,
        scene: &str,
        duration_ms: u64,
        now_ms: u64,
        max_age_ms: u64,
    ) -> Option<u64> {
        let (position, saved_at) = self.entries.get(scene).copied()?;
        if now_ms.saturating_sub(saved_at) > max_age_ms {
            return None;
        }
        // Within the last 5% counts as finished: restart.
        if duration_ms > 0 && position >= duration_ms - duration_ms / 20 {
            return None;
        }
        if position < 5_000 {
            return None;
        }
        Some(position)
    }

    pub fn prune(&mut self, now_ms: u64, max_age_ms: u64) -> usize {
        let before = self.entries.len();
        self.entries
            .retain(|_, (_, saved_at)| now_ms.saturating_sub(*saved_at) <= max_age_ms);
        before - self.entries.len()
    }
}

// ----------------------------------------------------------------
// F06 Browser editor (RM-7251..7300)
// ----------------------------------------------------------------

/// One edit operation inside a transaction. Inverses are
/// stored with the op so undo never recomputes (D18).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditOp {
    pub node: String,
    pub field: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditTransaction {
    pub label: String,
    pub ops: Vec<EditOp>,
    pub author: String,
    pub at_ms: u64,
}

impl EditTransaction {
    /// Semantic diff lines (D19): one per changed field,
    /// ordered by node then field for stable review output.
    pub fn diff_lines(&self) -> Vec<String> {
        let mut ops: Vec<&EditOp> = self.ops.iter().collect();
        ops.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.field.cmp(&b.field)));
        ops.iter()
            .map(|op| format!("{}.{}: {} -> {}", op.node, op.field, op.before, op.after))
            .collect()
    }

    pub fn inverse(&self) -> EditTransaction {
        EditTransaction {
            label: format!("undo {}", self.label),
            ops: self
                .ops
                .iter()
                .rev()
                .map(|op| EditOp {
                    node: op.node.clone(),
                    field: op.field.clone(),
                    before: op.after.clone(),
                    after: op.before.clone(),
                })
                .collect(),
            author: self.author.clone(),
            at_ms: self.at_ms,
        }
    }

    /// Conflict check (D19/D40): two transactions touching
    /// the same node field from the same base conflict; the
    /// later one must rebase, never silently overwrite.
    pub fn conflicts_with(&self, other: &EditTransaction) -> Vec<String> {
        let mut out = Vec::new();
        for mine in &self.ops {
            for theirs in &other.ops {
                if mine.node == theirs.node
                    && mine.field == theirs.field
                    && mine.before == theirs.before
                    && mine.after != theirs.after
                {
                    out.push(format!("{}.{}", mine.node, mine.field));
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

/// Selection model (D06-adjacent): single, additive toggle,
/// range over an ordered id list; selection never contains
/// ids outside the scene.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Selection {
    pub ids: Vec<String>,
    pub anchor: Option<String>,
}

impl Selection {
    pub fn click(&mut self, id: &str, additive: bool) {
        if additive {
            if let Some(pos) = self.ids.iter().position(|x| x == id) {
                self.ids.remove(pos);
            } else {
                self.ids.push(id.to_string());
            }
        } else {
            self.ids = vec![id.to_string()];
        }
        self.anchor = Some(id.to_string());
    }

    pub fn range(&mut self, ordered: &[String], to: &str) {
        let anchor = match &self.anchor {
            Some(a) => a.clone(),
            None => {
                self.click(to, false);
                return;
            }
        };
        let a = ordered.iter().position(|x| *x == anchor);
        let b = ordered.iter().position(|x| x == to);
        if let (Some(a), Some(b)) = (a, b) {
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            self.ids = ordered[lo..=hi].to_vec();
        }
    }

    pub fn retain_existing(&mut self, existing: &[String]) {
        self.ids.retain(|id| existing.contains(id));
        if let Some(anchor) = &self.anchor {
            if !existing.contains(anchor) {
                self.anchor = None;
            }
        }
    }
}

/// Snap engine (D12 interactive): grid snap plus guide snap;
/// the closest candidate within threshold wins, ties prefer
/// guides (author intent) over grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapResult {
    pub value: f64,
    pub snapped_to: Option<&'static str>,
}

pub fn snap_value(value: f64, grid: f64, guides: &[f64], threshold: f64) -> SnapResult {
    let mut best: Option<(f64, f64, &'static str)> = None; // (distance, target, kind)
    if grid > 0.0 {
        let target = (value / grid).round() * grid;
        best = Some(((value - target).abs(), target, "grid"));
    }
    for guide in guides {
        let distance = (value - guide).abs();
        let better = match best {
            None => true,
            Some((best_distance, _, kind)) => {
                distance < best_distance || (distance == best_distance && kind == "grid")
            }
        };
        if better {
            best = Some((distance, *guide, "guide"));
        }
    }
    match best {
        Some((distance, target, kind)) if distance <= threshold => SnapResult {
            value: target,
            snapped_to: Some(kind),
        },
        _ => SnapResult {
            value,
            snapped_to: None,
        },
    }
}

/// Clipboard payload (D08/D42): copied nodes carry their
/// subtree; paste remaps every id deterministically so a
/// paste can never collide with the source (D03-adjacent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardNode {
    pub id: String,
    pub parent: Option<String>,
    pub kind: String,
}

pub fn paste_remap(nodes: &[ClipboardNode], paste_seed: u64) -> Vec<ClipboardNode> {
    let map: BTreeMap<String, String> = nodes
        .iter()
        .map(|n| {
            let hash = fixture_hash(format!("{}:{}", paste_seed, n.id).as_bytes());
            (n.id.clone(), format!("{}-copy-{:08x}", n.id, hash as u32))
        })
        .collect();
    nodes
        .iter()
        .map(|n| ClipboardNode {
            id: map.get(&n.id).cloned().unwrap_or_else(|| n.id.clone()),
            parent: n
                .parent
                .as_ref()
                .map(|p| map.get(p).cloned().unwrap_or_else(|| p.clone())),
            kind: n.kind.clone(),
        })
        .collect()
}

/// Autosave journal (D18/D39): dirty transactions since the
/// last saved revision; recovery replays them in order and
/// reports the revision it recovered to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutosaveJournal {
    pub saved_revision: u64,
    pub pending: Vec<EditTransaction>,
}

impl AutosaveJournal {
    pub fn dirty(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn recovered_revision(&self) -> u64 {
        self.saved_revision + self.pending.len() as u64
    }

    pub fn mark_saved(&mut self) {
        self.saved_revision = self.recovered_revision();
        self.pending.clear();
    }

    /// Coalesce consecutive same-label transactions (typing,
    /// dragging) into one undo step, keeping earliest
    /// `before` and latest `after` per field.
    pub fn coalesce(&mut self) {
        let mut out: Vec<EditTransaction> = Vec::new();
        for tx in self.pending.drain(..) {
            match out.last_mut() {
                Some(last) if last.label == tx.label && last.author == tx.author => {
                    for op in tx.ops {
                        if let Some(existing) = last
                            .ops
                            .iter_mut()
                            .find(|o| o.node == op.node && o.field == op.field)
                        {
                            existing.after = op.after;
                        } else {
                            last.ops.push(op);
                        }
                    }
                    last.at_ms = tx.at_ms;
                }
                _ => out.push(tx),
            }
        }
        self.pending = out;
    }
}

// ----------------------------------------------------------------
// F07 Asset delivery (RM-7301..7350)
// ----------------------------------------------------------------

/// HTTP cache validator decision (D33): given stored ETag /
/// Last-Modified and the server's answer, decide reuse,
/// revalidate, or refetch. A 304 with no stored body is a
/// protocol error, never an empty asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheDecision {
    ReuseFresh,
    Revalidate,
    Refetch,
    ProtocolError,
}

pub fn cache_decision(
    stored_etag: Option<&str>,
    age_ms: u64,
    max_age_ms: u64,
    server_status: Option<u32>,
    server_etag: Option<&str>,
) -> CacheDecision {
    match server_status {
        Some(304) => {
            if stored_etag.is_some() {
                CacheDecision::ReuseFresh
            } else {
                CacheDecision::ProtocolError
            }
        }
        Some(200) => match (stored_etag, server_etag) {
            (Some(a), Some(b)) if a == b => CacheDecision::ReuseFresh,
            _ => CacheDecision::Refetch,
        },
        Some(_) => CacheDecision::Refetch,
        None => {
            if stored_etag.is_some() && age_ms <= max_age_ms {
                CacheDecision::ReuseFresh
            } else if stored_etag.is_some() {
                CacheDecision::Revalidate
            } else {
                CacheDecision::Refetch
            }
        }
    }
}

/// Range-resume planner with integrity (D33/D43): resume
/// only when the stored prefix hash matches the manifest
/// prefix hash; otherwise restart from byte zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumePlan {
    pub start_byte: u64,
    pub restart: bool,
    pub reason: &'static str,
}

pub fn range_resume_plan(
    total_bytes: u64,
    have_bytes: u64,
    have_prefix_hash: u64,
    manifest_prefix_hash: u64,
) -> ResumePlan {
    if have_bytes == 0 {
        return ResumePlan {
            start_byte: 0,
            restart: false,
            reason: "fresh_download",
        };
    }
    if have_bytes >= total_bytes {
        return ResumePlan {
            start_byte: total_bytes,
            restart: false,
            reason: "already_complete_verify_hash",
        };
    }
    if have_prefix_hash != manifest_prefix_hash {
        return ResumePlan {
            start_byte: 0,
            restart: true,
            reason: "prefix_hash_mismatch_restart",
        };
    }
    ResumePlan {
        start_byte: have_bytes,
        restart: false,
        reason: "resume_from_prefix",
    }
}

/// Critical-path priority scheduler (D12): assets needed for
/// first frame first, then by dependency depth, then size
/// ascending so small blockers land early.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryAsset {
    pub id: String,
    pub bytes: u64,
    pub first_frame: bool,
    pub depth: u32,
}

pub fn delivery_order(assets: &[DeliveryAsset]) -> Vec<String> {
    let mut sorted: Vec<&DeliveryAsset> = assets.iter().collect();
    sorted.sort_by(|a, b| {
        b.first_frame
            .cmp(&a.first_frame)
            .then_with(|| a.depth.cmp(&b.depth))
            .then_with(|| a.bytes.cmp(&b.bytes))
            .then_with(|| a.id.cmp(&b.id))
    });
    sorted.iter().map(|a| a.id.clone()).collect()
}

/// Prefetch budget (D37 cost, D13 memory): prefetch only
/// what fits the byte budget and the user's data-saver
/// setting; first-frame assets are never prefetched (they
/// are fetched, not speculative).
pub fn prefetch_plan(assets: &[DeliveryAsset], budget_bytes: u64, save_data: bool) -> Vec<String> {
    if save_data {
        return Vec::new();
    }
    let mut spent = 0u64;
    let mut out = Vec::new();
    for id in delivery_order(assets) {
        if let Some(asset) = assets.iter().find(|a| a.id == id) {
            if asset.first_frame {
                continue;
            }
            if spent + asset.bytes <= budget_bytes {
                spent += asset.bytes;
                out.push(id);
            }
        }
    }
    out
}

/// Signed-URL expiry (D14): a URL is usable only before its
/// expiry minus a clock-skew margin; expired URLs trigger a
/// re-sign, never a retry of the dead URL.
pub fn signed_url_state(expires_at_ms: u64, now_ms: u64, skew_ms: u64) -> &'static str {
    if now_ms + skew_ms < expires_at_ms {
        "usable"
    } else if now_ms < expires_at_ms {
        "expiring_resign_soon"
    } else {
        "expired_resign"
    }
}

/// Content-encoding negotiation (D33): prefer brotli, then
/// gzip, then identity; never accept an encoding the host
/// cannot decode.
pub fn negotiate_encoding(accept: &[&str], decodable: &[&str]) -> &'static str {
    for want in ["br", "gzip", "identity"] {
        if accept.contains(&want) && decodable.contains(&want) {
            return want;
        }
    }
    "identity"
}

// ----------------------------------------------------------------
// F08 Storage and caching (RM-7351..7400)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageClass {
    /// Scene/project data: evict last, backup first.
    Project,
    /// Downloaded assets: evictable, refetchable.
    Asset,
    /// Thumbnails/previews: evict first.
    Derived,
    /// Logs/telemetry queue: evict before assets.
    Operational,
}

impl StorageClass {
    pub fn eviction_rank(self) -> u8 {
        match self {
            StorageClass::Derived => 0,
            StorageClass::Operational => 1,
            StorageClass::Asset => 2,
            StorageClass::Project => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredItem {
    pub key: String,
    pub bytes: u64,
    pub class: StorageClass,
    pub last_used_ms: u64,
    pub pinned: bool,
}

/// Quota eviction plan (D13/D33): free at least `need_bytes`
/// evicting lowest class first, then least-recently-used;
/// pinned and project items are never in the plan.
pub fn eviction_plan(items: &[StoredItem], need_bytes: u64) -> (Vec<String>, u64) {
    let mut candidates: Vec<&StoredItem> = items
        .iter()
        .filter(|i| !i.pinned && i.class != StorageClass::Project)
        .collect();
    candidates.sort_by(|a, b| {
        a.class
            .eviction_rank()
            .cmp(&b.class.eviction_rank())
            .then_with(|| a.last_used_ms.cmp(&b.last_used_ms))
            .then_with(|| a.key.cmp(&b.key))
    });
    let mut freed = 0u64;
    let mut keys = Vec::new();
    for item in candidates {
        if freed >= need_bytes {
            break;
        }
        freed += item.bytes;
        keys.push(item.key.clone());
    }
    (keys, freed)
}

/// Schema migration steps (D20): ordered, each step named;
/// migrating down is refused with the export-first hint.
pub fn storage_migration_plan(from: u32, to: u32) -> Result<Vec<&'static str>, &'static str> {
    if from == to {
        return Ok(Vec::new());
    }
    if to < from {
        return Err("wf_storage_downgrade_export_first");
    }
    let steps: &[(u32, &str)] = &[
        (2, "v2_add_asset_hash_index"),
        (3, "v3_split_project_and_asset_stores"),
        (4, "v4_add_resume_and_caption_stores"),
        (5, "v5_encrypt_operational_store"),
    ];
    let plan: Vec<&'static str> = steps
        .iter()
        .filter(|(version, _)| *version > from && *version <= to)
        .map(|(_, name)| *name)
        .collect();
    if plan.len() as u32 != to - from {
        return Err("wf_storage_migration_gap");
    }
    Ok(plan)
}

/// Write-ahead journal for storage transactions (D18/D40):
/// intent -> apply -> commit; recovery rolls back intents
/// without a commit record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalEntry {
    pub tx: u64,
    pub key: String,
    pub committed: bool,
}

pub fn wal_recovery(entries: &[WalEntry]) -> (Vec<u64>, Vec<u64>) {
    let mut committed: Vec<u64> = entries
        .iter()
        .filter(|e| e.committed)
        .map(|e| e.tx)
        .collect();
    let mut rollback: Vec<u64> = entries
        .iter()
        .filter(|e| !e.committed && !committed.contains(&e.tx))
        .map(|e| e.tx)
        .collect();
    committed.sort_unstable();
    committed.dedup();
    rollback.sort_unstable();
    rollback.dedup();
    (committed, rollback)
}

/// Corruption quarantine (D39): items whose stored hash does
/// not match their bytes are quarantined (kept, renamed,
/// reported), never silently deleted; refetchable classes
/// get a repair action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarantineItem {
    pub key: String,
    pub repair: &'static str,
}

pub fn quarantine_scan(items: &[(StoredItem, u64, u64)]) -> Vec<QuarantineItem> {
    items
        .iter()
        .filter(|(_, stored_hash, actual_hash)| stored_hash != actual_hash)
        .map(|(item, _, _)| QuarantineItem {
            key: item.key.clone(),
            repair: match item.class {
                StorageClass::Asset | StorageClass::Derived => "refetch_from_manifest",
                StorageClass::Project => "restore_from_backup_or_export",
                StorageClass::Operational => "drop_and_log",
            },
        })
        .collect()
}

/// Backup bundle manifest (D39/D49): every project item with
/// hash and size; restore verifies before writing anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEntry {
    pub key: String,
    pub bytes: u64,
    pub hash_hex: String,
}

pub fn backup_manifest(
    items: &[StoredItem],
    hashes: &BTreeMap<String, String>,
) -> Vec<BackupEntry> {
    let mut out: Vec<BackupEntry> = items
        .iter()
        .filter(|i| i.class == StorageClass::Project)
        .filter_map(|i| {
            hashes.get(&i.key).map(|hash| BackupEntry {
                key: i.key.clone(),
                bytes: i.bytes,
                hash_hex: hash.clone(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

pub fn verify_backup(
    manifest: &[BackupEntry],
    actual: &BTreeMap<String, (u64, String)>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for entry in manifest {
        match actual.get(&entry.key) {
            None => problems.push(format!("missing:{}", entry.key)),
            Some((bytes, hash)) => {
                if *bytes != entry.bytes || *hash != entry.hash_hex {
                    problems.push(format!("mismatch:{}", entry.key));
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_requires_origin_and_nonce() {
        let mut hs = EmbedHandshake::new(vec!["https://example.com".into()]);
        hs.on_ready("0123456789abcdef").expect("ready");
        assert!(hs
            .on_echo("https://evil.example", "0123456789abcdef")
            .is_err());
        let mut hs = EmbedHandshake::new(vec!["https://example.com".into()]);
        hs.on_ready("0123456789abcdef").expect("ready");
        hs.on_echo("https://example.com", "0123456789abcdef")
            .expect("echo");
        assert!(hs.accepts_commands());
    }

    #[test]
    fn playlist_and_caption_selection() {
        let mut list = Playlist {
            items: vec!["a".into(), "b".into(), "c".into()],
            index: 0,
            repeat: RepeatMode::Off,
        };
        assert_eq!(list.advance(), Some("b"));
        list.shuffle(42);
        assert_eq!(list.current(), Some("b"));
        let tracks = vec![
            CaptionTrack {
                lang: "en".into(),
                label: "English".into(),
                forced: false,
                is_default: true,
            },
            CaptionTrack {
                lang: "bn".into(),
                label: "Bangla".into(),
                forced: false,
                is_default: false,
            },
        ];
        assert_eq!(
            select_caption_track(&tracks, &["bn-BD", "en"]).map(|t| t.lang.as_str()),
            Some("bn")
        );
    }

    #[test]
    fn editor_transactions_conflict_and_coalesce() {
        let tx = EditTransaction {
            label: "rename".into(),
            ops: vec![EditOp {
                node: "hero".into(),
                field: "name".into(),
                before: "a".into(),
                after: "b".into(),
            }],
            author: "u1".into(),
            at_ms: 1,
        };
        let other = EditTransaction {
            ops: vec![EditOp {
                after: "c".into(),
                ..tx.ops[0].clone()
            }],
            ..tx.clone()
        };
        assert_eq!(tx.conflicts_with(&other), vec!["hero.name".to_string()]);
        assert_eq!(tx.inverse().ops[0].after, "a");
        let mut journal = AutosaveJournal {
            saved_revision: 7,
            pending: vec![tx.clone(), tx],
        };
        journal.coalesce();
        assert_eq!(journal.pending.len(), 1);
        assert_eq!(journal.recovered_revision(), 8);
    }

    #[test]
    fn snap_prefers_guides_on_tie() {
        let result = snap_value(10.4, 1.0, &[10.0], 0.5);
        assert_eq!(result.value, 10.0);
        assert_eq!(result.snapped_to, Some("guide"));
    }

    #[test]
    fn delivery_decisions() {
        assert_eq!(
            cache_decision(Some("e1"), 0, 1000, Some(304), None),
            CacheDecision::ReuseFresh
        );
        assert_eq!(
            cache_decision(None, 0, 1000, Some(304), None),
            CacheDecision::ProtocolError
        );
        assert!(range_resume_plan(100, 40, 1, 2).restart);
        assert_eq!(negotiate_encoding(&["gzip", "br"], &["gzip"]), "gzip");
    }

    #[test]
    fn storage_eviction_and_migration() {
        let items = vec![
            StoredItem {
                key: "thumb".into(),
                bytes: 100,
                class: StorageClass::Derived,
                last_used_ms: 1,
                pinned: false,
            },
            StoredItem {
                key: "scene".into(),
                bytes: 100,
                class: StorageClass::Project,
                last_used_ms: 0,
                pinned: false,
            },
        ];
        let (keys, freed) = eviction_plan(&items, 50);
        assert_eq!(keys, vec!["thumb".to_string()]);
        assert_eq!(freed, 100);
        assert_eq!(storage_migration_plan(1, 3).expect("plan").len(), 2);
        assert!(storage_migration_plan(3, 1).is_err());
    }
}
