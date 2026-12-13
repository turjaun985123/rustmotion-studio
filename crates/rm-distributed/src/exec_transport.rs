//! Loopback transport protocol for pipeline execution wiring
//! (Phase C; RM-1752/RM-1753/RM-1765/RM-1779 execution leg,
//! Plan 3 G06/G07/G08 x D32).
//!
//! Pure protocol logic only: frame codec, stream reassembly,
//! handshake negotiation, acknowledgement window and heartbeat
//! liveness over caller-injected time. No sockets, no threads,
//! no I/O — the host owns the actual loopback connection and
//! feeds bytes through [`FrameDecoder`]. Local-first law:
//! [`validate_loopback_endpoint`] refuses anything that is not
//! loopback, so a worker/coordinator pair can never silently
//! become a network service through this protocol.

use std::collections::BTreeSet;

pub const TRANSPORT_PROTOCOL_VERSION: u16 = 1;
pub const MIN_SUPPORTED_VERSION: u16 = 1;
pub const FRAME_MAGIC: [u8; 4] = *b"RMTP";
/// magic(4) + version(2) + kind(1) + flags(1) + seq(8) + len(4).
pub const FRAME_HEADER_LEN: usize = 20;
pub const FRAME_TRAILER_LEN: usize = 4;
pub const DEFAULT_MAX_FRAME_BYTES: usize = 1024 * 1024;
pub const HARD_MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    Invalid(String),
    UnsupportedVersion(u16),
    FrameTooLarge(usize),
    Corrupt(String),
    SequenceGap { expected: u64, got: u64 },
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(m) => write!(f, "invalid: {m}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported protocol version: {v}"),
            Self::FrameTooLarge(n) => write!(f, "frame too large: {n} bytes"),
            Self::Corrupt(m) => write!(f, "corrupt frame: {m}"),
            Self::SequenceGap { expected, got } => {
                write!(f, "sequence gap: expected {expected}, got {got}")
            }
        }
    }
}
impl std::error::Error for TransportError {}
pub type TResult<T> = Result<T, TransportError>;

fn invalid(m: impl Into<String>) -> TransportError {
    TransportError::Invalid(m.into())
}

/// FNV-1a 32-bit. Integrity check against torn/corrupt bytes on
/// a local pipe; explicitly not a cryptographic MAC.
pub fn checksum32(bytes: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &b in bytes {
        hash ^= u32::from(b);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageKind {
    Hello,
    HelloAck,
    ClaimRequest,
    ClaimGrant,
    Heartbeat,
    Progress,
    ResultReport,
    Cancel,
    Ack,
    Goodbye,
}

impl MessageKind {
    pub fn code(self) -> u8 {
        match self {
            Self::Hello => 1,
            Self::HelloAck => 2,
            Self::ClaimRequest => 3,
            Self::ClaimGrant => 4,
            Self::Heartbeat => 5,
            Self::Progress => 6,
            Self::ResultReport => 7,
            Self::Cancel => 8,
            Self::Ack => 9,
            Self::Goodbye => 10,
        }
    }
    pub fn from_code(code: u8) -> TResult<Self> {
        Ok(match code {
            1 => Self::Hello,
            2 => Self::HelloAck,
            3 => Self::ClaimRequest,
            4 => Self::ClaimGrant,
            5 => Self::Heartbeat,
            6 => Self::Progress,
            7 => Self::ResultReport,
            8 => Self::Cancel,
            9 => Self::Ack,
            10 => Self::Goodbye,
            other => return Err(TransportError::Corrupt(format!("unknown kind {other}"))),
        })
    }
    /// Kinds that must be acknowledged by the peer; the sender
    /// keeps them in the retransmit window until acked.
    pub fn requires_ack(self) -> bool {
        matches!(
            self,
            Self::ClaimGrant | Self::ResultReport | Self::Cancel | Self::Goodbye
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: MessageKind,
    pub seq: u64,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self, max_frame_bytes: usize) -> TResult<Vec<u8>> {
        let limit = max_frame_bytes.clamp(1, HARD_MAX_FRAME_BYTES);
        if self.payload.len() > limit {
            return Err(TransportError::FrameTooLarge(self.payload.len()));
        }
        let mut out = Vec::with_capacity(FRAME_HEADER_LEN + self.payload.len() + 4);
        out.extend_from_slice(&FRAME_MAGIC);
        out.extend_from_slice(&TRANSPORT_PROTOCOL_VERSION.to_le_bytes());
        out.push(self.kind.code());
        out.push(0); // flags, reserved; must be zero in v1
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.payload);
        let sum = checksum32(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        Ok(out)
    }
}

/// Incremental decoder: feed arbitrary byte chunks (partial
/// reads from a pipe/socket), get back whole verified frames.
#[derive(Debug, Clone)]
pub struct FrameDecoder {
    buffer: Vec<u8>,
    max_frame_bytes: usize,
    expected_seq: Option<u64>,
}

impl FrameDecoder {
    pub fn new(max_frame_bytes: usize) -> Self {
        Self {
            buffer: Vec::new(),
            max_frame_bytes: max_frame_bytes.clamp(1, HARD_MAX_FRAME_BYTES),
            expected_seq: None,
        }
    }

    pub fn buffered_bytes(&self) -> usize {
        self.buffer.len()
    }

    /// Reset sequence tracking (new connection after reconnect;
    /// the handshake re-establishes the starting sequence).
    pub fn reset_sequence(&mut self) {
        self.expected_seq = None;
        self.buffer.clear();
    }

    pub fn feed(&mut self, bytes: &[u8]) -> TResult<Vec<Frame>> {
        self.buffer.extend_from_slice(bytes);
        let mut frames = Vec::new();
        loop {
            if self.buffer.len() < FRAME_HEADER_LEN {
                break;
            }
            if self.buffer[0..4] != FRAME_MAGIC {
                return Err(TransportError::Corrupt("bad magic".to_string()));
            }
            let version = u16::from_le_bytes([self.buffer[4], self.buffer[5]]);
            if version < MIN_SUPPORTED_VERSION || version > TRANSPORT_PROTOCOL_VERSION {
                return Err(TransportError::UnsupportedVersion(version));
            }
            if self.buffer[7] != 0 {
                return Err(TransportError::Corrupt("nonzero reserved flags".to_string()));
            }
            let payload_len = u32::from_le_bytes([
                self.buffer[16],
                self.buffer[17],
                self.buffer[18],
                self.buffer[19],
            ]) as usize;
            if payload_len > self.max_frame_bytes {
                return Err(TransportError::FrameTooLarge(payload_len));
            }
            let total = FRAME_HEADER_LEN + payload_len + FRAME_TRAILER_LEN;
            if self.buffer.len() < total {
                break; // torn/partial read: wait for more bytes
            }
            let stored = u32::from_le_bytes([
                self.buffer[total - 4],
                self.buffer[total - 3],
                self.buffer[total - 2],
                self.buffer[total - 1],
            ]);
            if checksum32(&self.buffer[..total - 4]) != stored {
                return Err(TransportError::Corrupt("checksum mismatch".to_string()));
            }
            let kind = MessageKind::from_code(self.buffer[6])?;
            let mut seq_bytes = [0u8; 8];
            seq_bytes.copy_from_slice(&self.buffer[8..16]);
            let seq = u64::from_le_bytes(seq_bytes);
            if let Some(expected) = self.expected_seq {
                if seq != expected {
                    return Err(TransportError::SequenceGap {
                        expected,
                        got: seq,
                    });
                }
            }
            self.expected_seq = Some(seq.wrapping_add(1));
            let payload = self.buffer[FRAME_HEADER_LEN..FRAME_HEADER_LEN + payload_len].to_vec();
            self.buffer.drain(..total);
            frames.push(Frame { kind, seq, payload });
        }
        Ok(frames)
    }
}

/// Local-first endpoint law: only loopback hosts, explicit port.
pub fn validate_loopback_endpoint(host: &str, port: u16) -> TResult<()> {
    if port == 0 {
        return Err(invalid("port must be explicit, not 0"));
    }
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    let loopback = matches!(host, "127.0.0.1" | "::1" | "localhost")
        || host.strip_prefix("127.").is_some_and(|rest| {
            rest.split('.').count() == 3
                && rest
                    .split('.')
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        });
    if !loopback {
        return Err(invalid(format!(
            "refusing non-loopback endpoint {host:?}: pipeline transport is local-first"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    pub min_version: u16,
    pub max_version: u16,
    pub peer_id: String,
    pub capabilities: BTreeSet<String>,
    pub max_frame_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Negotiated {
    pub version: u16,
    pub capabilities: BTreeSet<String>,
    pub max_frame_bytes: usize,
}

/// Negotiate the highest common version, intersected
/// capabilities and the smaller frame cap. Fails closed when
/// versions do not overlap or a required capability is absent.
pub fn negotiate(local: &Hello, remote: &Hello, required: &[&str]) -> TResult<Negotiated> {
    if local.peer_id.trim().is_empty() || remote.peer_id.trim().is_empty() {
        return Err(invalid("peer_id must not be empty"));
    }
    if local.peer_id == remote.peer_id {
        return Err(invalid("peer_id collision: both ends claim the same id"));
    }
    let version = local.max_version.min(remote.max_version);
    if version < local.min_version.max(remote.min_version) {
        return Err(TransportError::UnsupportedVersion(version));
    }
    let capabilities: BTreeSet<String> = local
        .capabilities
        .intersection(&remote.capabilities)
        .cloned()
        .collect();
    for req in required {
        if !capabilities.contains(*req) {
            return Err(invalid(format!("required capability not negotiated: {req}")));
        }
    }
    Ok(Negotiated {
        version,
        capabilities,
        max_frame_bytes: local
            .max_frame_bytes
            .min(remote.max_frame_bytes)
            .clamp(1, HARD_MAX_FRAME_BYTES),
    })
}

/// Sender-side retransmit window for ack-required frames.
#[derive(Debug, Clone)]
pub struct AckWindow {
    capacity: usize,
    unacked: Vec<(u64, u64)>, // (seq, sent_at_ms)
    next_seq: u64,
}

impl AckWindow {
    pub fn new(capacity: usize, start_seq: u64) -> Self {
        Self {
            capacity: capacity.max(1),
            unacked: Vec::new(),
            next_seq: start_seq,
        }
    }

    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    pub fn in_flight(&self) -> usize {
        self.unacked.len()
    }

    pub fn can_send(&self, kind: MessageKind) -> bool {
        !kind.requires_ack() || self.unacked.len() < self.capacity
    }

    /// Record a sent frame; returns its sequence number.
    pub fn record_sent(&mut self, kind: MessageKind, now_ms: u64) -> TResult<u64> {
        if !self.can_send(kind) {
            return Err(invalid("ack window full: peer is not acknowledging"));
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        if kind.requires_ack() {
            self.unacked.push((seq, now_ms));
        }
        Ok(seq)
    }

    /// Cumulative ack: everything up to and including `seq`.
    /// Returns how many frames were retired. Duplicate/stale
    /// acks retire zero and are not an error.
    pub fn acknowledge(&mut self, seq: u64) -> usize {
        let before = self.unacked.len();
        self.unacked.retain(|(s, _)| *s > seq);
        before - self.unacked.len()
    }

    /// Sequences whose ack is overdue and must be retransmitted
    /// (or the connection declared dead by the caller).
    pub fn overdue(&self, now_ms: u64, ack_timeout_ms: u64) -> Vec<u64> {
        self.unacked
            .iter()
            .filter(|(_, sent)| now_ms.saturating_sub(*sent) >= ack_timeout_ms)
            .map(|(seq, _)| *seq)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    Alive,
    Suspect,
    Dead,
}

/// Heartbeat liveness over injected time.
#[derive(Debug, Clone)]
pub struct Heartbeat {
    interval_ms: u64,
    last_seen_ms: u64,
    last_sent_ms: u64,
}

impl Heartbeat {
    pub fn new(interval_ms: u64, now_ms: u64) -> Self {
        Self {
            interval_ms: interval_ms.max(1),
            last_seen_ms: now_ms,
            last_sent_ms: now_ms,
        }
    }

    pub fn note_received(&mut self, now_ms: u64) {
        self.last_seen_ms = self.last_seen_ms.max(now_ms);
    }

    pub fn due_to_send(&self, now_ms: u64) -> bool {
        now_ms.saturating_sub(self.last_sent_ms) >= self.interval_ms
    }

    pub fn note_sent(&mut self, now_ms: u64) {
        self.last_sent_ms = now_ms;
    }

    /// Alive within 2 intervals, suspect within 4, else dead.
    pub fn liveness(&self, now_ms: u64) -> Liveness {
        let silent = now_ms.saturating_sub(self.last_seen_ms);
        if silent <= self.interval_ms.saturating_mul(2) {
            Liveness::Alive
        } else if silent <= self.interval_ms.saturating_mul(4) {
            Liveness::Suspect
        } else {
            Liveness::Dead
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(peer: &str, caps: &[&str]) -> Hello {
        Hello {
            min_version: 1,
            max_version: 1,
            peer_id: peer.to_string(),
            capabilities: caps.iter().map(|c| c.to_string()).collect(),
            max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        }
    }

    #[test]
    fn frame_round_trip_and_partial_feed() {
        let frame = Frame {
            kind: MessageKind::ClaimGrant,
            seq: 7,
            payload: b"job-42".to_vec(),
        };
        let bytes = frame.encode(DEFAULT_MAX_FRAME_BYTES).unwrap();
        let mut dec = FrameDecoder::new(DEFAULT_MAX_FRAME_BYTES);
        assert!(dec.feed(&bytes[..5]).unwrap().is_empty());
        assert_eq!(dec.buffered_bytes(), 5);
        let got = dec.feed(&bytes[5..]).unwrap();
        assert_eq!(got, vec![frame]);
    }

    #[test]
    fn two_frames_in_one_chunk_and_sequence_enforced() {
        let a = Frame {
            kind: MessageKind::Heartbeat,
            seq: 0,
            payload: vec![],
        };
        let b = Frame {
            kind: MessageKind::Progress,
            seq: 1,
            payload: vec![1, 2, 3],
        };
        let mut bytes = a.encode(1024).unwrap();
        bytes.extend(b.encode(1024).unwrap());
        let mut dec = FrameDecoder::new(1024);
        assert_eq!(dec.feed(&bytes).unwrap().len(), 2);
        let gap = Frame {
            kind: MessageKind::Progress,
            seq: 9,
            payload: vec![],
        };
        let err = dec.feed(&gap.encode(1024).unwrap()).unwrap_err();
        assert_eq!(
            err,
            TransportError::SequenceGap {
                expected: 2,
                got: 9
            }
        );
    }

    #[test]
    fn corrupt_and_oversize_frames_refused() {
        let frame = Frame {
            kind: MessageKind::Ack,
            seq: 0,
            payload: b"hello".to_vec(),
        };
        let mut bytes = frame.encode(1024).unwrap();
        bytes[FRAME_HEADER_LEN] ^= 0xff;
        let mut dec = FrameDecoder::new(1024);
        assert!(matches!(dec.feed(&bytes), Err(TransportError::Corrupt(_))));
        let big = Frame {
            kind: MessageKind::Progress,
            seq: 0,
            payload: vec![0u8; 2048],
        };
        assert!(matches!(
            big.encode(1024),
            Err(TransportError::FrameTooLarge(2048))
        ));
        let mut dec = FrameDecoder::new(1024);
        assert!(matches!(
            dec.feed(&big.encode(4096).unwrap()),
            Err(TransportError::FrameTooLarge(2048))
        ));
    }

    #[test]
    fn loopback_only_endpoints() {
        assert!(validate_loopback_endpoint("127.0.0.1", 9000).is_ok());
        assert!(validate_loopback_endpoint("127.0.0.53", 9000).is_ok());
        assert!(validate_loopback_endpoint("::1", 9000).is_ok());
        assert!(validate_loopback_endpoint("localhost", 9000).is_ok());
        assert!(validate_loopback_endpoint("192.168.1.5", 9000).is_err());
        assert!(validate_loopback_endpoint("example.com", 9000).is_err());
        assert!(validate_loopback_endpoint("127.0.0.1", 0).is_err());
        assert!(validate_loopback_endpoint("127.999.0.1x", 9000).is_err());
    }

    #[test]
    fn negotiation_intersects_and_fails_closed() {
        let local = hello("coord", &["claim", "progress", "cancel"]);
        let remote = hello("worker-1", &["claim", "progress"]);
        let n = negotiate(&local, &remote, &["claim"]).unwrap();
        assert_eq!(n.version, 1);
        assert!(n.capabilities.contains("progress"));
        assert!(!n.capabilities.contains("cancel"));
        assert!(negotiate(&local, &remote, &["cancel"]).is_err());
        let same = hello("coord", &["claim"]);
        assert!(negotiate(&local, &same, &[]).is_err());
        let mut future = hello("worker-2", &["claim"]);
        future.min_version = 2;
        future.max_version = 3;
        assert!(matches!(
            negotiate(&local, &future, &[]),
            Err(TransportError::UnsupportedVersion(_))
        ));
    }

    #[test]
    fn ack_window_capacity_cumulative_ack_and_overdue() {
        let mut win = AckWindow::new(2, 100);
        assert_eq!(win.record_sent(MessageKind::ClaimGrant, 0).unwrap(), 100);
        assert_eq!(win.record_sent(MessageKind::Cancel, 10).unwrap(), 101);
        assert!(!win.can_send(MessageKind::ClaimGrant));
        assert!(win.can_send(MessageKind::Heartbeat));
        assert_eq!(win.record_sent(MessageKind::Heartbeat, 20).unwrap(), 102);
        assert_eq!(win.in_flight(), 2);
        assert_eq!(win.overdue(5_000, 1_000), vec![100, 101]);
        assert_eq!(win.acknowledge(100), 1);
        assert_eq!(win.acknowledge(100), 0); // stale ack is harmless
        assert!(win.can_send(MessageKind::ClaimGrant));
        assert_eq!(win.next_seq(), 103);
    }

    #[test]
    fn heartbeat_liveness_bands() {
        let mut hb = Heartbeat::new(1_000, 0);
        assert!(!hb.due_to_send(500));
        assert!(hb.due_to_send(1_000));
        hb.note_sent(1_000);
        assert_eq!(hb.liveness(2_000), Liveness::Alive);
        assert_eq!(hb.liveness(3_000), Liveness::Suspect);
        assert_eq!(hb.liveness(9_000), Liveness::Dead);
        hb.note_received(9_000);
        assert_eq!(hb.liveness(9_500), Liveness::Alive);
    }

    #[test]
    fn kind_codes_round_trip_and_ack_policy() {
        for kind in [
            MessageKind::Hello,
            MessageKind::HelloAck,
            MessageKind::ClaimRequest,
            MessageKind::ClaimGrant,
            MessageKind::Heartbeat,
            MessageKind::Progress,
            MessageKind::ResultReport,
            MessageKind::Cancel,
            MessageKind::Ack,
            MessageKind::Goodbye,
        ] {
            assert_eq!(MessageKind::from_code(kind.code()).unwrap(), kind);
        }
        assert!(MessageKind::from_code(99).is_err());
        assert!(MessageKind::ResultReport.requires_ack());
        assert!(!MessageKind::Progress.requires_ack());
    }
}
