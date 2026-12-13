//! Append-only journal persistence format for pipeline
//! execution wiring (Phase C; RM-1751/RM-1752/RM-1756/
//! RM-1774/RM-1777 execution leg, Plan 3 G06/G09/G14 x
//! D18/D39).
//!
//! Pure format + recovery logic: the host owns the file and
//! supplies bytes; this module decides what is durable, what
//! is a torn tail from a crash mid-append, and when a
//! snapshot/compaction is due. Records are hash-chained
//! (FNV-1a 64 over previous hash + record body) so a
//! truncated, reordered or edited journal is detected on
//! replay instead of silently resurrected. FNV is an
//! integrity chain, not a signature — see `pipeline_jobs`
//! audit chain for the same honesty boundary.

pub const JOURNAL_FORMAT_VERSION: u16 = 1;
pub const JOURNAL_MAGIC: [u8; 4] = *b"RMJR";
/// magic(4) + version(2) + reserved(2).
pub const JOURNAL_HEADER_LEN: usize = 8;
/// seq(8) + kind(1) + reserved(3) + len(4) + prev_hash(8).
pub const RECORD_HEADER_LEN: usize = 24;
pub const RECORD_TRAILER_LEN: usize = 8;
pub const MAX_RECORD_PAYLOAD: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalError {
    Invalid(String),
    Corrupt(String),
    UnsupportedVersion(u16),
}

impl std::fmt::Display for JournalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::Corrupt(m) => write!(f, "corrupt journal: {m}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported journal version: {v}"),
        }
    }
}
impl std::error::Error for JournalError {}
pub type JResult<T> = Result<T, JournalError>;

pub fn hash64(seed: u64, bytes: &[u8]) -> u64 {
    let mut hash = if seed == 0 {
        0xcbf2_9ce4_8422_2325
    } else {
        seed
    };
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecordKind {
    JobSubmitted,
    JobClaimed,
    JobProgress,
    JobCompleted,
    JobFailed,
    JobCancelled,
    ArtifactCommitted,
    Checkpoint,
    SnapshotMarker,
}

impl RecordKind {
    pub fn code(self) -> u8 {
        match self {
            Self::JobSubmitted => 1,
            Self::JobClaimed => 2,
            Self::JobProgress => 3,
            Self::JobCompleted => 4,
            Self::JobFailed => 5,
            Self::JobCancelled => 6,
            Self::ArtifactCommitted => 7,
            Self::Checkpoint => 8,
            Self::SnapshotMarker => 9,
        }
    }
    pub fn from_code(code: u8) -> JResult<Self> {
        Ok(match code {
            1 => Self::JobSubmitted,
            2 => Self::JobClaimed,
            3 => Self::JobProgress,
            4 => Self::JobCompleted,
            5 => Self::JobFailed,
            6 => Self::JobCancelled,
            7 => Self::ArtifactCommitted,
            8 => Self::Checkpoint,
            9 => Self::SnapshotMarker,
            other => {
                return Err(JournalError::Corrupt(format!(
                    "unknown record kind {other}"
                )))
            }
        })
    }
    /// Terminal records end a job's story; replay uses them to
    /// decide what must not be resurrected after a crash.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::JobCompleted | Self::JobFailed | Self::JobCancelled
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRecord {
    pub seq: u64,
    pub kind: RecordKind,
    /// Caller-defined key, e.g. job id. Kept in the payload
    /// envelope as `key_len(2) + key + body` by `encode`.
    pub key: String,
    pub body: Vec<u8>,
    pub prev_hash: u64,
    pub hash: u64,
}

fn record_hash(seq: u64, kind: RecordKind, prev_hash: u64, payload: &[u8]) -> u64 {
    let mut h = hash64(prev_hash, &seq.to_le_bytes());
    h = hash64(h, &[kind.code()]);
    hash64(h, payload)
}

impl JournalRecord {
    pub fn new(seq: u64, kind: RecordKind, key: &str, body: Vec<u8>, prev_hash: u64) -> Self {
        let payload = encode_payload(key, &body);
        let hash = record_hash(seq, kind, prev_hash, &payload);
        Self {
            seq,
            kind,
            key: key.to_string(),
            body,
            prev_hash,
            hash,
        }
    }

    pub fn encode(&self) -> JResult<Vec<u8>> {
        let payload = encode_payload(&self.key, &self.body);
        if payload.len() > MAX_RECORD_PAYLOAD {
            return Err(JournalError::Invalid(format!(
                "record payload {} exceeds cap {MAX_RECORD_PAYLOAD}",
                payload.len()
            )));
        }
        let mut out = Vec::with_capacity(RECORD_HEADER_LEN + payload.len() + RECORD_TRAILER_LEN);
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.push(self.kind.code());
        out.extend_from_slice(&[0, 0, 0]);
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.prev_hash.to_le_bytes());
        out.extend_from_slice(&payload);
        out.extend_from_slice(&self.hash.to_le_bytes());
        Ok(out)
    }
}

fn encode_payload(key: &str, body: &[u8]) -> Vec<u8> {
    let key_bytes = key.as_bytes();
    let mut payload = Vec::with_capacity(2 + key_bytes.len() + body.len());
    payload.extend_from_slice(&(key_bytes.len().min(u16::MAX as usize) as u16).to_le_bytes());
    payload.extend_from_slice(&key_bytes[..key_bytes.len().min(u16::MAX as usize)]);
    payload.extend_from_slice(body);
    payload
}

pub fn journal_header() -> Vec<u8> {
    let mut out = Vec::with_capacity(JOURNAL_HEADER_LEN);
    out.extend_from_slice(&JOURNAL_MAGIC);
    out.extend_from_slice(&JOURNAL_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    pub records: Vec<JournalRecord>,
    /// Bytes after the last whole verified record: a torn
    /// tail from a crash mid-append. The host truncates the
    /// file to `durable_bytes` before appending again.
    pub torn_tail_bytes: usize,
    pub durable_bytes: usize,
    pub last_seq: Option<u64>,
    pub last_hash: u64,
}

/// Replay a whole journal image. A torn tail (incomplete last
/// record) is recoverable and reported, never an error; a
/// hash-chain break, sequence gap or bad magic in the middle
/// is corruption and fails closed.
pub fn replay(bytes: &[u8]) -> JResult<Replay> {
    if bytes.len() < JOURNAL_HEADER_LEN {
        return Ok(Replay {
            records: Vec::new(),
            torn_tail_bytes: bytes.len(),
            durable_bytes: 0,
            last_seq: None,
            last_hash: 0,
        });
    }
    if bytes[0..4] != JOURNAL_MAGIC {
        return Err(JournalError::Corrupt("bad magic".to_string()));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != JOURNAL_FORMAT_VERSION {
        return Err(JournalError::UnsupportedVersion(version));
    }
    let mut offset = JOURNAL_HEADER_LEN;
    let mut records = Vec::new();
    let mut prev_hash = 0u64;
    let mut expected_seq: Option<u64> = None;
    while offset < bytes.len() {
        let remaining = bytes.len() - offset;
        if remaining < RECORD_HEADER_LEN {
            break; // torn tail
        }
        let header = &bytes[offset..offset + RECORD_HEADER_LEN];
        let mut seq_bytes = [0u8; 8];
        seq_bytes.copy_from_slice(&header[0..8]);
        let seq = u64::from_le_bytes(seq_bytes);
        let payload_len =
            u32::from_le_bytes([header[12], header[13], header[14], header[15]]) as usize;
        if payload_len > MAX_RECORD_PAYLOAD {
            return Err(JournalError::Corrupt(format!(
                "record at seq {seq} claims {payload_len} payload bytes"
            )));
        }
        let total = RECORD_HEADER_LEN + payload_len + RECORD_TRAILER_LEN;
        if remaining < total {
            break; // torn tail: crash mid-append
        }
        let mut prev_bytes = [0u8; 8];
        prev_bytes.copy_from_slice(&header[16..24]);
        let stored_prev = u64::from_le_bytes(prev_bytes);
        if stored_prev != prev_hash {
            return Err(JournalError::Corrupt(format!(
                "hash chain break at seq {seq}"
            )));
        }
        if let Some(expected) = expected_seq {
            if seq != expected {
                return Err(JournalError::Corrupt(format!(
                    "sequence gap: expected {expected}, got {seq}"
                )));
            }
        }
        let kind = RecordKind::from_code(header[8])?;
        let payload = &bytes[offset + RECORD_HEADER_LEN..offset + RECORD_HEADER_LEN + payload_len];
        let mut hash_bytes = [0u8; 8];
        hash_bytes
            .copy_from_slice(&bytes[offset + RECORD_HEADER_LEN + payload_len..offset + total]);
        let stored_hash = u64::from_le_bytes(hash_bytes);
        if record_hash(seq, kind, stored_prev, payload) != stored_hash {
            return Err(JournalError::Corrupt(format!(
                "record hash mismatch at seq {seq}"
            )));
        }
        if payload.len() < 2 {
            return Err(JournalError::Corrupt(format!(
                "record at seq {seq} has no key envelope"
            )));
        }
        let key_len = u16::from_le_bytes([payload[0], payload[1]]) as usize;
        if 2 + key_len > payload.len() {
            return Err(JournalError::Corrupt(format!(
                "record at seq {seq} key overruns payload"
            )));
        }
        let key = String::from_utf8_lossy(&payload[2..2 + key_len]).into_owned();
        records.push(JournalRecord {
            seq,
            kind,
            key,
            body: payload[2 + key_len..].to_vec(),
            prev_hash: stored_prev,
            hash: stored_hash,
        });
        prev_hash = stored_hash;
        expected_seq = Some(seq.wrapping_add(1));
        offset += total;
    }
    Ok(Replay {
        last_seq: records.last().map(|r| r.seq),
        records,
        torn_tail_bytes: bytes.len() - offset,
        durable_bytes: offset,
        last_hash: prev_hash,
    })
}

/// Writer-side state: next sequence + chain head, plus the
/// fsync batching decision so durability policy is explicit
/// and testable instead of scattered through host code.
#[derive(Debug, Clone)]
pub struct JournalWriter {
    next_seq: u64,
    last_hash: u64,
    records_since_sync: usize,
    bytes_since_sync: usize,
    sync_every_records: usize,
    sync_every_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncDecision {
    /// Buffer it; a later record (or shutdown) will sync.
    Defer,
    /// Host must flush + fsync before acknowledging.
    SyncNow,
}

impl JournalWriter {
    pub fn new(sync_every_records: usize, sync_every_bytes: usize) -> Self {
        Self {
            next_seq: 0,
            last_hash: 0,
            records_since_sync: 0,
            bytes_since_sync: 0,
            sync_every_records: sync_every_records.max(1),
            sync_every_bytes: sync_every_bytes.max(1),
        }
    }

    /// Resume after replay: continue the chain, never reuse a
    /// sequence number a crash may already have exposed.
    pub fn resume(replayed: &Replay, sync_every_records: usize, sync_every_bytes: usize) -> Self {
        let mut writer = Self::new(sync_every_records, sync_every_bytes);
        writer.next_seq = replayed.last_seq.map_or(0, |s| s.wrapping_add(1));
        writer.last_hash = replayed.last_hash;
        writer
    }

    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Append one record; returns its encoded bytes and
    /// whether the host must sync before acknowledging the
    /// operation to anyone. Terminal and artifact-commit
    /// records always sync: acknowledging them without
    /// durability is how exactly-once claims die.
    pub fn append(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: Vec<u8>,
    ) -> JResult<(Vec<u8>, SyncDecision)> {
        if key.trim().is_empty() {
            return Err(JournalError::Invalid(
                "record key must not be empty".to_string(),
            ));
        }
        let record = JournalRecord::new(self.next_seq, kind, key, body, self.last_hash);
        let bytes = record.encode()?;
        self.last_hash = record.hash;
        self.next_seq = self.next_seq.wrapping_add(1);
        self.records_since_sync += 1;
        self.bytes_since_sync += bytes.len();
        let must_sync = kind.is_terminal()
            || kind == RecordKind::ArtifactCommitted
            || kind == RecordKind::SnapshotMarker
            || self.records_since_sync >= self.sync_every_records
            || self.bytes_since_sync >= self.sync_every_bytes;
        if must_sync {
            self.records_since_sync = 0;
            self.bytes_since_sync = 0;
            Ok((bytes, SyncDecision::SyncNow))
        } else {
            Ok((bytes, SyncDecision::Defer))
        }
    }

    pub fn pending_unsynced(&self) -> (usize, usize) {
        (self.records_since_sync, self.bytes_since_sync)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactionPlan {
    pub due: bool,
    pub reason: String,
    /// Records before the last snapshot marker may be dropped
    /// once the snapshot itself is durable.
    pub droppable_records: usize,
}

/// Decide whether snapshot + compaction is due. Pure advice;
/// the host writes the snapshot, syncs it, appends a
/// SnapshotMarker, and only then truncates.
pub fn compaction_plan(replayed: &Replay, max_records: usize, max_bytes: usize) -> CompactionPlan {
    let total = replayed.records.len();
    let last_snapshot = replayed
        .records
        .iter()
        .rposition(|r| r.kind == RecordKind::SnapshotMarker);
    let droppable = last_snapshot.map_or(0, |i| i + 1);
    if total >= max_records.max(1) {
        CompactionPlan {
            due: true,
            reason: format!("{total} records at/over cap {}", max_records.max(1)),
            droppable_records: droppable,
        }
    } else if replayed.durable_bytes >= max_bytes.max(1) {
        CompactionPlan {
            due: true,
            reason: format!(
                "{} durable bytes at/over cap {}",
                replayed.durable_bytes,
                max_bytes.max(1)
            ),
            droppable_records: droppable,
        }
    } else {
        CompactionPlan {
            due: false,
            reason: "within caps".to_string(),
            droppable_records: droppable,
        }
    }
}

/// Keys whose last record is non-terminal: exactly the work a
/// restart must reconcile (requeue, resume or fail) — never
/// silently drop, never resurrect terminal work.
pub fn open_keys(replayed: &Replay) -> Vec<String> {
    let mut open: Vec<String> = Vec::new();
    for record in &replayed.records {
        if record.kind.is_terminal() {
            open.retain(|k| k != &record.key);
        } else if record.kind == RecordKind::JobSubmitted && !open.contains(&record.key) {
            open.push(record.key.clone());
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    fn journal_with(entries: &[(RecordKind, &str)]) -> Vec<u8> {
        let mut bytes = journal_header();
        let mut writer = JournalWriter::new(100, 1_000_000);
        for (kind, key) in entries {
            let (encoded, _) = writer.append(*kind, key, b"body".to_vec()).unwrap();
            bytes.extend(encoded);
        }
        bytes
    }

    #[test]
    fn append_replay_round_trip_and_chain() {
        let bytes = journal_with(&[
            (RecordKind::JobSubmitted, "job-1"),
            (RecordKind::JobClaimed, "job-1"),
            (RecordKind::JobCompleted, "job-1"),
        ]);
        let replayed = replay(&bytes).unwrap();
        assert_eq!(replayed.records.len(), 3);
        assert_eq!(replayed.torn_tail_bytes, 0);
        assert_eq!(replayed.durable_bytes, bytes.len());
        assert_eq!(replayed.last_seq, Some(2));
        assert_eq!(replayed.records[1].prev_hash, replayed.records[0].hash);
        assert_eq!(replayed.records[0].key, "job-1");
        assert_eq!(replayed.records[0].body, b"body".to_vec());
    }

    #[test]
    fn torn_tail_is_recoverable_not_corrupt() {
        let mut bytes = journal_with(&[(RecordKind::JobSubmitted, "job-1")]);
        let durable = bytes.len();
        bytes.extend_from_slice(&[0xaa; 10]); // crash mid-append
        let replayed = replay(&bytes).unwrap();
        assert_eq!(replayed.records.len(), 1);
        assert_eq!(replayed.torn_tail_bytes, 10);
        assert_eq!(replayed.durable_bytes, durable);
        // Empty / header-only journals replay clean.
        assert_eq!(replay(&[]).unwrap().records.len(), 0);
        assert_eq!(replay(&journal_header()).unwrap().records.len(), 0);
    }

    #[test]
    fn edited_record_breaks_chain_and_fails_closed() {
        let mut bytes = journal_with(&[
            (RecordKind::JobSubmitted, "job-1"),
            (RecordKind::JobCompleted, "job-1"),
        ]);
        let pos = JOURNAL_HEADER_LEN + RECORD_HEADER_LEN + 4;
        bytes[pos] ^= 0xff;
        assert!(matches!(replay(&bytes), Err(JournalError::Corrupt(_))));
        let mut bad_magic = journal_with(&[(RecordKind::JobSubmitted, "j")]);
        bad_magic[0] = b'X';
        assert!(replay(&bad_magic).is_err());
    }

    #[test]
    fn resume_continues_sequence_and_chain() {
        let bytes = journal_with(&[(RecordKind::JobSubmitted, "job-1")]);
        let replayed = replay(&bytes).unwrap();
        let mut writer = JournalWriter::resume(&replayed, 100, 1_000_000);
        assert_eq!(writer.next_seq(), 1);
        let (encoded, _) = writer
            .append(RecordKind::JobCompleted, "job-1", vec![])
            .unwrap();
        let mut full = bytes;
        full.extend(encoded);
        let again = replay(&full).unwrap();
        assert_eq!(again.records.len(), 2);
        assert_eq!(again.last_seq, Some(1));
    }

    #[test]
    fn sync_policy_terminal_always_and_batching() {
        let mut writer = JournalWriter::new(3, 1_000_000);
        let (_, d1) = writer
            .append(RecordKind::JobSubmitted, "j", vec![])
            .unwrap();
        assert_eq!(d1, SyncDecision::Defer);
        let (_, d2) = writer.append(RecordKind::JobProgress, "j", vec![]).unwrap();
        assert_eq!(d2, SyncDecision::Defer);
        let (_, d3) = writer.append(RecordKind::JobProgress, "j", vec![]).unwrap();
        assert_eq!(d3, SyncDecision::SyncNow); // batch cap hit
        assert_eq!(writer.pending_unsynced(), (0, 0));
        let (_, d4) = writer
            .append(RecordKind::JobCompleted, "j", vec![])
            .unwrap();
        assert_eq!(d4, SyncDecision::SyncNow); // terminal always
        assert!(writer.append(RecordKind::JobProgress, " ", vec![]).is_err());
    }

    #[test]
    fn open_keys_excludes_terminal_work() {
        let bytes = journal_with(&[
            (RecordKind::JobSubmitted, "job-1"),
            (RecordKind::JobSubmitted, "job-2"),
            (RecordKind::JobCompleted, "job-1"),
            (RecordKind::JobSubmitted, "job-3"),
            (RecordKind::JobCancelled, "job-3"),
        ]);
        let replayed = replay(&bytes).unwrap();
        assert_eq!(open_keys(&replayed), vec!["job-2".to_string()]);
    }

    #[test]
    fn compaction_due_by_records_or_bytes() {
        let bytes = journal_with(&[
            (RecordKind::JobSubmitted, "j"),
            (RecordKind::SnapshotMarker, "snap"),
            (RecordKind::JobProgress, "j"),
        ]);
        let replayed = replay(&bytes).unwrap();
        let plan = compaction_plan(&replayed, 3, usize::MAX);
        assert!(plan.due);
        assert_eq!(plan.droppable_records, 2);
        assert!(!compaction_plan(&replayed, 100, usize::MAX).due);
        assert!(compaction_plan(&replayed, 100, 10).due);
    }
}
