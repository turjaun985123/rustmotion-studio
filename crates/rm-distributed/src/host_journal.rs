//! Journal file host (Phase D; RM-1751/RM-1756/RM-1774/
//! RM-1777 execution leg, Plan 3 G06/G09/G14 x D18/D39).
//!
//! The real file host over the pure `exec_journal` core:
//! open/create with crash recovery (replay, truncate a torn
//! tail to the durable prefix, resume the hash chain without
//! sequence reuse), append with the core's fsync policy
//! actually executed (`sync_all` before acknowledging a
//! terminal/artifact record), an opt-in single-writer lock
//! file, and snapshot compaction that rewrites the journal
//! atomically (temp file + sync + rename) keeping only
//! records after the last snapshot marker, re-chained.
//!
//! Honesty boundaries: `sync_all` is as durable as the
//! filesystem and device honour fsync — no stronger claim.
//! The lock file is advisory and local (a crashed holder
//! leaves it behind for an operator to remove; it is never
//! silently stolen). Compaction drops pre-snapshot records
//! only after the caller has made the snapshot itself
//! durable; this host cannot verify that, so the API names
//! the precondition instead of pretending to check it.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::exec_journal::{
    compaction_plan, journal_header, open_keys, replay, CompactionPlan, JournalError,
    JournalRecord, JournalWriter, RecordKind, Replay, SyncDecision, JOURNAL_HEADER_LEN,
};

#[derive(Debug)]
pub enum HostJournalError {
    Journal(JournalError),
    Io { path: String, source: io::Error },
    /// Another live host holds the single-writer lock.
    Locked { path: String },
    Invalid(String),
}

impl std::fmt::Display for HostJournalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Journal(e) => write!(f, "journal: {e}"),
            Self::Io { path, source } => write!(f, "journal io on {path}: {source}"),
            Self::Locked { path } => {
                write!(f, "journal {path} is locked by another writer")
            }
            Self::Invalid(m) => write!(f, "invalid journal host use: {m}"),
        }
    }
}
impl std::error::Error for HostJournalError {}
impl From<JournalError> for HostJournalError {
    fn from(e: JournalError) -> Self {
        Self::Journal(e)
    }
}
pub type HResult<T> = Result<T, HostJournalError>;

fn io_err(path: &Path, source: io::Error) -> HostJournalError {
    HostJournalError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// What recovery found when the journal was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryReport {
    /// Whole verified records replayed.
    pub records: usize,
    /// Torn-tail bytes truncated away (crash mid-append).
    pub torn_tail_truncated: usize,
    /// True when a fresh journal (header only) was created.
    pub created: bool,
    /// Keys whose last record is non-terminal: work a restart
    /// must reconcile, never silently drop or resurrect.
    pub open_keys: Vec<String>,
    pub last_seq: Option<u64>,
}

/// Outcome of one append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppendOutcome {
    pub seq: u64,
    /// True when the record was flushed and `sync_all`ed
    /// before this call returned (terminal/artifact records
    /// and batching-policy boundaries always are).
    pub synced: bool,
}

/// Outcome of a compaction attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactionOutcome {
    pub compacted: bool,
    pub reason: String,
    pub records_before: usize,
    pub records_after: usize,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

/// Advisory single-writer lock: a `create_new` lock file
/// removed on drop. A crash leaves it in place on purpose —
/// recovery is an operator decision, not a race to steal.
#[derive(Debug)]
pub struct JournalLock {
    lock_path: PathBuf,
}

impl Drop for JournalLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

fn lock_path_for(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".lock");
    PathBuf::from(s)
}

/// An open journal file plus its writer state. Single-writer
/// by contract; use [`JournalFileHost::open_locked`] to
/// enforce that between cooperating local processes.
#[derive(Debug)]
pub struct JournalFileHost {
    path: PathBuf,
    file: File,
    writer: JournalWriter,
    sync_every_records: usize,
    sync_every_bytes: usize,
    replayed: Replay,
    _lock: Option<JournalLock>,
}

impl JournalFileHost {
    /// Open (creating if absent) and recover. A torn tail is
    /// truncated to the durable prefix; mid-journal
    /// corruption fails closed and the file is left untouched
    /// for inspection. `sync_every_records`/`sync_every_bytes`
    /// feed the core batching policy.
    pub fn open(
        path: &Path,
        sync_every_records: usize,
        sync_every_bytes: usize,
    ) -> HResult<(Self, RecoveryReport)> {
        Self::open_inner(path, sync_every_records, sync_every_bytes, None)
    }

    /// Like [`Self::open`], but first takes the advisory
    /// single-writer lock; a second live holder is refused.
    pub fn open_locked(
        path: &Path,
        sync_every_records: usize,
        sync_every_bytes: usize,
    ) -> HResult<(Self, RecoveryReport)> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
            }
        }
        let lock_path = lock_path_for(path);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(mut f) => {
                let _ = writeln!(f, "pid {}", std::process::id());
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                return Err(HostJournalError::Locked {
                    path: path.display().to_string(),
                });
            }
            Err(e) => return Err(io_err(&lock_path, e)),
        }
        let lock = JournalLock { lock_path };
        Self::open_inner(path, sync_every_records, sync_every_bytes, Some(lock))
    }

    fn open_inner(
        path: &Path,
        sync_every_records: usize,
        sync_every_bytes: usize,
        lock: Option<JournalLock>,
    ) -> HResult<(Self, RecoveryReport)> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
            }
        }
        let existing = match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(io_err(path, e)),
        };
        let mut created = false;
        let replayed = match &existing {
            None => {
                created = true;
                replay(&journal_header())?
            }
            Some(bytes) if bytes.is_empty() => {
                created = true;
                replay(&journal_header())?
            }
            Some(bytes) => replay(bytes)?,
        };
        let torn = replayed.torn_tail_bytes;
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|e| io_err(path, e))?;
        if created || replayed.durable_bytes == 0 {
            // Fresh file, or a header torn by a crash before
            // any record landed: (re)write the header and
            // make it durable before any append is acked.
            file.set_len(0).map_err(|e| io_err(path, e))?;
            file.seek(SeekFrom::Start(0)).map_err(|e| io_err(path, e))?;
            file.write_all(&journal_header())
                .map_err(|e| io_err(path, e))?;
            file.sync_all().map_err(|e| io_err(path, e))?;
        } else if torn > 0 {
            file.set_len(replayed.durable_bytes as u64)
                .map_err(|e| io_err(path, e))?;
            file.sync_all().map_err(|e| io_err(path, e))?;
        }
        file.seek(SeekFrom::End(0)).map_err(|e| io_err(path, e))?;
        let writer = JournalWriter::resume(&replayed, sync_every_records, sync_every_bytes);
        let report = RecoveryReport {
            records: replayed.records.len(),
            torn_tail_truncated: torn,
            created,
            open_keys: open_keys(&replayed),
            last_seq: replayed.last_seq,
        };
        Ok((
            JournalFileHost {
                path: path.to_path_buf(),
                file,
                writer,
                sync_every_records,
                sync_every_bytes,
                replayed,
                _lock: lock,
            },
            report,
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Records as of open/last compaction. Appends after open
    /// are not reflected until [`Self::refresh`]; the writer
    /// state (next seq, chain head) is always current.
    pub fn replayed(&self) -> &Replay {
        &self.replayed
    }

    pub fn next_seq(&self) -> u64 {
        self.writer.next_seq()
    }

    /// Append one record, executing the core sync decision:
    /// `SyncNow` flushes and `sync_all`s before returning.
    pub fn append(
        &mut self,
        kind: RecordKind,
        key: &str,
        body: Vec<u8>,
    ) -> HResult<AppendOutcome> {
        let seq = self.writer.next_seq();
        let (bytes, decision) = self.writer.append(kind, key, body)?;
        self.file
            .write_all(&bytes)
            .map_err(|e| io_err(&self.path, e))?;
        let synced = decision == SyncDecision::SyncNow;
        if synced {
            self.file.sync_all().map_err(|e| io_err(&self.path, e))?;
        }
        Ok(AppendOutcome { seq, synced })
    }

    /// Force durability of everything appended so far.
    pub fn sync(&mut self) -> HResult<()> {
        self.file.sync_all().map_err(|e| io_err(&self.path, e))
    }

    /// Re-read and re-replay the file (after appends, or to
    /// verify what a crash would recover). Does not truncate;
    /// a torn tail is reported in the returned replay.
    pub fn refresh(&mut self) -> HResult<Replay> {
        self.sync()?;
        let mut bytes = Vec::new();
        let mut reader = File::open(&self.path).map_err(|e| io_err(&self.path, e))?;
        reader
            .read_to_end(&mut bytes)
            .map_err(|e| io_err(&self.path, e))?;
        let replayed = replay(&bytes)?;
        self.replayed = replayed.clone();
        Ok(replayed)
    }

    /// The core compaction advice for the current replay.
    pub fn compaction_plan(&self, max_records: usize, max_bytes: usize) -> CompactionPlan {
        compaction_plan(&self.replayed, max_records, max_bytes)
    }

    /// Compact if due and a snapshot marker exists: rewrite
    /// the journal keeping the last snapshot marker (as the
    /// chain anchor) and every record after it, re-chained
    /// from a zero head with
    /// their original sequence numbers preserved (so a later
    /// append never reuses a seq). The rewrite is atomic
    /// (temp sibling + sync + rename + reopen). The caller
    /// must already have made the snapshot durable — see the
    /// module honesty boundary. With no snapshot marker, or
    /// when not due, this is a reported no-op.
    pub fn compact(
        &mut self,
        max_records: usize,
        max_bytes: usize,
    ) -> HResult<CompactionOutcome> {
        let replayed = self.refresh()?;
        let plan = compaction_plan(&replayed, max_records, max_bytes);
        let bytes_before = fs::metadata(&self.path)
            .map_or(replayed.durable_bytes as u64, |m| m.len());
        let unchanged = |reason: String| CompactionOutcome {
            compacted: false,
            reason,
            records_before: replayed.records.len(),
            records_after: replayed.records.len(),
            bytes_before,
            bytes_after: bytes_before,
        };
        if !plan.due {
            return Ok(unchanged(plan.reason));
        }
        if plan.droppable_records == 0 {
            return Ok(unchanged(
                "compaction due but no snapshot marker: refusing to drop records"
                    .to_string(),
            ));
        }
        let kept = &replayed.records[plan.droppable_records - 1..];
        let mut image = journal_header();
        let mut prev_hash = 0u64;
        for record in kept {
            let rechained = JournalRecord::new(
                record.seq,
                record.kind,
                &record.key,
                record.body.clone(),
                prev_hash,
            );
            prev_hash = rechained.hash;
            image.extend(rechained.encode()?);
        }
        // Verify the new image replays cleanly before it
        // replaces the old journal.
        let verified = replay(&image)?;
        if verified.records.len() != kept.len() || verified.torn_tail_bytes != 0 {
            return Err(HostJournalError::Invalid(
                "compacted image failed self-verification".to_string(),
            ));
        }
        let tmp_path = {
            let mut s = self.path.as_os_str().to_owned();
            s.push(".compact-tmp");
            PathBuf::from(s)
        };
        {
            let mut tmp = File::create(&tmp_path).map_err(|e| io_err(&tmp_path, e))?;
            tmp.write_all(&image).map_err(|e| io_err(&tmp_path, e))?;
            tmp.sync_all().map_err(|e| io_err(&tmp_path, e))?;
        }
        fs::rename(&tmp_path, &self.path).map_err(|e| io_err(&self.path, e))?;
        // Reopen the replaced file and resume the writer from
        // the verified image so seq/chain continue correctly.
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .map_err(|e| io_err(&self.path, e))?;
        file.seek(SeekFrom::End(0)).map_err(|e| io_err(&self.path, e))?;
        self.file = file;
        // Resume from the verified image: same chain head and
        // next sequence as before compaction, caller's
        // batching thresholds preserved.
        self.writer = JournalWriter::resume(
            &verified,
            self.sync_every_records,
            self.sync_every_bytes,
        );
        let bytes_after = image.len() as u64;
        self.replayed = verified;
        Ok(CompactionOutcome {
            compacted: true,
            reason: plan.reason,
            records_before: replayed.records.len(),
            records_after: kept.len(),
            bytes_before,
            bytes_after,
        })
    }

    /// Current on-disk length (header + records + any torn
    /// tail not yet recovered).
    pub fn file_len(&self) -> HResult<u64> {
        Ok(fs::metadata(&self.path)
            .map_err(|e| io_err(&self.path, e))?
            .len())
    }

    /// Header length, for callers sizing buffers.
    pub const fn header_len() -> usize {
        JOURNAL_HEADER_LEN
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_journal(test: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "rm-host-journal-{}-{test}-{n}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir.join("pipeline.journal")
    }

    fn cleanup(path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }

    #[test]
    fn create_append_reopen_recovers_and_continues_chain() {
        let path = temp_journal("roundtrip");
        let (mut host, report) = JournalFileHost::open(&path, 100, 1_000_000).unwrap();
        assert!(report.created);
        assert_eq!(report.records, 0);
        let a = host
            .append(RecordKind::JobSubmitted, "job-1", b"spec".to_vec())
            .unwrap();
        assert_eq!(a.seq, 0);
        assert!(!a.synced, "non-terminal defers under batching policy");
        let b = host
            .append(RecordKind::JobCompleted, "job-1", b"ok".to_vec())
            .unwrap();
        assert_eq!(b.seq, 1);
        assert!(b.synced, "terminal records always sync");
        drop(host);

        let (mut host, report) = JournalFileHost::open(&path, 100, 1_000_000).unwrap();
        assert!(!report.created);
        assert_eq!(report.records, 2);
        assert_eq!(report.torn_tail_truncated, 0);
        assert!(report.open_keys.is_empty(), "terminal job not resurrected");
        assert_eq!(report.last_seq, Some(1));
        let c = host
            .append(RecordKind::JobSubmitted, "job-2", Vec::new())
            .unwrap();
        assert_eq!(c.seq, 2, "sequence never reused after reopen");
        let replayed = host.refresh().unwrap();
        assert_eq!(replayed.records.len(), 3);
        assert_eq!(open_keys(&replayed), vec!["job-2".to_string()]);
        drop(host);
        cleanup(&path);
    }

    #[test]
    fn torn_tail_is_truncated_and_append_resumes() {
        let path = temp_journal("torn");
        let (mut host, _) = JournalFileHost::open(&path, 1, 1).unwrap();
        host.append(RecordKind::JobSubmitted, "job-1", b"x".to_vec())
            .unwrap();
        drop(host);
        // Simulate a crash mid-append: partial record bytes.
        {
            let mut f = OpenOptions::new().append(true).open(&path).unwrap();
            f.write_all(&[9u8; 10]).unwrap();
            f.sync_all().unwrap();
        }
        let (mut host, report) = JournalFileHost::open(&path, 1, 1).unwrap();
        assert_eq!(report.records, 1);
        assert_eq!(report.torn_tail_truncated, 10);
        assert_eq!(report.open_keys, vec!["job-1".to_string()]);
        let next = host
            .append(RecordKind::JobFailed, "job-1", b"boom".to_vec())
            .unwrap();
        assert_eq!(next.seq, 1);
        assert_eq!(host.refresh().unwrap().records.len(), 2);
        drop(host);
        cleanup(&path);
    }

    #[test]
    fn mid_journal_corruption_fails_closed_untouched() {
        let path = temp_journal("corrupt");
        let (mut host, _) = JournalFileHost::open(&path, 1, 1).unwrap();
        host.append(RecordKind::JobSubmitted, "job-1", b"payload".to_vec())
            .unwrap();
        host.append(RecordKind::JobCompleted, "job-1", b"ok".to_vec())
            .unwrap();
        drop(host);
        let mut bytes = fs::read(&path).unwrap();
        let original_len = bytes.len();
        // Flip a payload byte inside the first record.
        bytes[JOURNAL_HEADER_LEN + 30] ^= 0xff;
        fs::write(&path, &bytes).unwrap();
        let result = JournalFileHost::open(&path, 1, 1);
        assert!(matches!(result, Err(HostJournalError::Journal(_))));
        assert_eq!(
            fs::metadata(&path).unwrap().len(),
            original_len as u64,
            "corrupt file left for inspection"
        );
        cleanup(&path);
    }

    #[test]
    fn single_writer_lock_refuses_second_holder() {
        let path = temp_journal("lock");
        let (host, _) = JournalFileHost::open_locked(&path, 1, 1).unwrap();
        let second = JournalFileHost::open_locked(&path, 1, 1);
        assert!(matches!(second, Err(HostJournalError::Locked { .. })));
        drop(host);
        let (host, _) = JournalFileHost::open_locked(&path, 1, 1).unwrap();
        drop(host);
        cleanup(&path);
    }

    #[test]
    fn compaction_keeps_post_snapshot_records_and_seq() {
        let path = temp_journal("compact");
        let (mut host, _) = JournalFileHost::open(&path, 1, 1).unwrap();
        host.append(RecordKind::JobSubmitted, "job-1", b"a".to_vec())
            .unwrap();
        host.append(RecordKind::JobCompleted, "job-1", b"b".to_vec())
            .unwrap();
        host.append(RecordKind::SnapshotMarker, "snap-1", b"s".to_vec())
            .unwrap();
        host.append(RecordKind::JobSubmitted, "job-2", b"c".to_vec())
            .unwrap();
        let outcome = host.compact(4, usize::MAX).unwrap();
        assert!(outcome.compacted, "{}", outcome.reason);
        assert_eq!(outcome.records_before, 4);
        assert_eq!(outcome.records_after, 2, "snapshot marker retained as anchor");
        assert!(outcome.bytes_after < outcome.bytes_before);
        // Appending after compaction continues seq and chain.
        let next = host
            .append(RecordKind::JobCompleted, "job-2", b"d".to_vec())
            .unwrap();
        assert_eq!(next.seq, 4);
        let replayed = host.refresh().unwrap();
        assert_eq!(replayed.records.len(), 3);
        assert_eq!(replayed.records[0].kind, RecordKind::SnapshotMarker);
        assert_eq!(replayed.records[1].key, "job-2");
        assert!(open_keys(&replayed).is_empty());
        drop(host);
        // And the compacted journal reopens cleanly.
        let (_host, report) = JournalFileHost::open(&path, 1, 1).unwrap();
        assert_eq!(report.records, 3);
        assert_eq!(report.last_seq, Some(4));
        cleanup(&path);
    }

    #[test]
    fn compaction_without_snapshot_marker_refuses_to_drop() {
        let path = temp_journal("compact-refuse");
        let (mut host, _) = JournalFileHost::open(&path, 1, 1).unwrap();
        host.append(RecordKind::JobSubmitted, "job-1", Vec::new())
            .unwrap();
        host.append(RecordKind::JobSubmitted, "job-2", Vec::new())
            .unwrap();
        let outcome = host.compact(2, usize::MAX).unwrap();
        assert!(!outcome.compacted);
        assert_eq!(outcome.records_after, 2);
        drop(host);
        cleanup(&path);
    }
}
