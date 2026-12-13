//! Loopback transport host (Phase D; RM-1752/RM-1753/RM-1765/
//! RM-1779 execution leg, Plan 3 G06/G07/G08 x D32).
//!
//! The real socket host over the pure `exec_transport` core:
//! a std [`TcpListener`] bound to loopback only, a hello
//! handshake negotiated by `exec_transport::negotiate`, framed
//! messages through `Frame`/`FrameDecoder`, cumulative acks for
//! ack-required kinds, and heartbeat liveness. Local-first law
//! is enforced twice: the bind/connect endpoint must pass
//! `validate_loopback_endpoint` (the ephemeral test bind is the
//! one explicit exception, and it still binds `127.0.0.1`), and
//! an accepted peer whose address is not loopback is dropped
//! before any frame is read. No TLS, no auth token, no
//! non-loopback mode exists here — that is deliberate, not an
//! omission: this transport must never silently become a
//! network service. Anything needing a remote worker needs a
//! different, explicitly approved transport.

use std::collections::BTreeSet;
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::exec_transport::{
    negotiate, validate_loopback_endpoint, AckWindow, Frame, FrameDecoder, Heartbeat, Hello,
    Liveness, MessageKind, Negotiated, TransportError, DEFAULT_MAX_FRAME_BYTES,
};

/// Default per-connection ack window (unacked ack-required
/// frames) and heartbeat interval for hosts that do not tune.
pub const DEFAULT_ACK_CAPACITY: usize = 64;
pub const DEFAULT_HEARTBEAT_INTERVAL_MS: u64 = 5_000;
/// Read poll slice: bounds how long `recv` can overshoot its
/// deadline and how often a dead peer is noticed.
const READ_POLL_MS: u64 = 25;

#[derive(Debug)]
pub enum HostTransportError {
    /// Protocol-core refusal (loopback law, negotiation,
    /// corrupt/oversize/gap frames).
    Protocol(TransportError),
    Io(io::Error),
    /// Peer closed the connection (clean EOF or goodbye).
    Closed,
    /// No whole frame arrived before the caller's deadline.
    Timeout,
    Invalid(String),
}

impl std::fmt::Display for HostTransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Protocol(e) => write!(f, "transport protocol: {e}"),
            Self::Io(e) => write!(f, "transport io: {e}"),
            Self::Closed => write!(f, "transport closed by peer"),
            Self::Timeout => write!(f, "transport receive timed out"),
            Self::Invalid(m) => write!(f, "invalid transport host use: {m}"),
        }
    }
}
impl std::error::Error for HostTransportError {}
impl From<TransportError> for HostTransportError {
    fn from(e: TransportError) -> Self {
        Self::Protocol(e)
    }
}
impl From<io::Error> for HostTransportError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
pub type HResult<T> = Result<T, HostTransportError>;

fn invalid(m: impl Into<String>) -> HostTransportError {
    HostTransportError::Invalid(m.into())
}

/// Wire form of `exec_transport::Hello` (the core type is pure
/// logic and carries no serde derives).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HelloWire {
    min_version: u16,
    max_version: u16,
    peer_id: String,
    capabilities: BTreeSet<String>,
    max_frame_bytes: usize,
}

impl From<&Hello> for HelloWire {
    fn from(h: &Hello) -> Self {
        Self {
            min_version: h.min_version,
            max_version: h.max_version,
            peer_id: h.peer_id.clone(),
            capabilities: h.capabilities.clone(),
            max_frame_bytes: h.max_frame_bytes,
        }
    }
}

impl From<HelloWire> for Hello {
    fn from(w: HelloWire) -> Self {
        Hello {
            min_version: w.min_version,
            max_version: w.max_version,
            peer_id: w.peer_id,
            capabilities: w.capabilities,
            max_frame_bytes: w.max_frame_bytes,
        }
    }
}

/// A loopback-only listener. Construct via [`bind_loopback`]
/// (explicit port, validated) or [`bind_ephemeral_loopback`]
/// (OS-assigned port on 127.0.0.1, for tests and short-lived
/// local pairs that publish the chosen address themselves).
#[derive(Debug)]
pub struct LoopbackListener {
    listener: TcpListener,
}

impl LoopbackListener {
    pub fn local_addr(&self) -> HResult<SocketAddr> {
        Ok(self.listener.local_addr()?)
    }

    /// Accept one peer, refusing a non-loopback peer address
    /// before reading anything. Blocks up to `timeout`.
    pub fn accept(&self, timeout: Duration) -> HResult<TcpStream> {
        self.listener.set_nonblocking(true)?;
        let deadline = Instant::now() + timeout;
        loop {
            match self.listener.accept() {
                Ok((stream, peer)) => {
                    if !peer.ip().is_loopback() {
                        // Drop the stream: a non-loopback peer
                        // gets no handshake, no error frame.
                        return Err(invalid(format!(
                            "refusing non-loopback peer {peer}"
                        )));
                    }
                    stream.set_nonblocking(false)?;
                    stream.set_nodelay(true)?;
                    return Ok(stream);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Err(HostTransportError::Timeout);
                    }
                    std::thread::sleep(Duration::from_millis(READ_POLL_MS.min(10)));
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Accept one peer and run the server side of the hello
    /// handshake: read the peer's Hello, negotiate, reply
    /// HelloAck carrying this host's hello, and return the
    /// established connection. Fails closed on version or
    /// required-capability mismatch; the peer then sees a
    /// closed socket, never a half-open session.
    pub fn accept_hello(
        &self,
        local: &Hello,
        required: &[&str],
        timeout: Duration,
    ) -> HResult<Connection> {
        let stream = self.accept(timeout)?;
        Connection::handshake(stream, local, required, timeout, false)
    }
}

/// Bind an explicit loopback endpoint. `host` must satisfy the
/// core loopback law (`127.0.0.1`, `127.x.y.z`, `::1`,
/// `localhost`) and `port` must be explicit.
pub fn bind_loopback(host: &str, port: u16) -> HResult<LoopbackListener> {
    validate_loopback_endpoint(host, port)?;
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    let listener = if host == "localhost" {
        TcpListener::bind(("127.0.0.1", port))?
    } else {
        TcpListener::bind((host, port))?
    };
    let addr = listener.local_addr()?;
    if !addr.ip().is_loopback() {
        return Err(invalid(format!("bound address {addr} is not loopback")));
    }
    Ok(LoopbackListener { listener })
}

/// Bind `127.0.0.1:0` (OS-assigned port). The core endpoint
/// law rejects port 0 for configured endpoints; this entry
/// point exists for tests and ephemeral local pairs and is
/// still loopback-only by construction.
pub fn bind_ephemeral_loopback() -> HResult<LoopbackListener> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    Ok(LoopbackListener { listener })
}

/// Connect to a loopback peer and run the client side of the
/// hello handshake. `addr` must be loopback; there is no way
/// to dial a remote host through this module.
pub fn connect_loopback(
    addr: SocketAddr,
    local: &Hello,
    required: &[&str],
    timeout: Duration,
) -> HResult<Connection> {
    if !addr.ip().is_loopback() {
        return Err(invalid(format!(
            "refusing non-loopback connect target {addr}"
        )));
    }
    validate_loopback_endpoint(&addr.ip().to_string(), addr.port())?;
    let stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_nodelay(true)?;
    Connection::handshake(stream, local, required, timeout, true)
}

/// One established loopback connection: framed sends through
/// the ack window, framed receives through the incremental
/// decoder, automatic cumulative acks, heartbeat tracking.
/// Sequence numbers are per-direction; the hello exchange
/// consumes sequence 0 in each direction.
#[derive(Debug)]
pub struct Connection {
    stream: TcpStream,
    decoder: FrameDecoder,
    ack_window: AckWindow,
    heartbeat: Heartbeat,
    negotiated: Negotiated,
    remote_peer_id: String,
    pending: Vec<Frame>,
    closed: bool,
}

impl Connection {
    fn handshake(
        stream: TcpStream,
        local: &Hello,
        required: &[&str],
        timeout: Duration,
        initiator: bool,
    ) -> HResult<Self> {
        let peer = stream.peer_addr()?;
        if !peer.ip().is_loopback() {
            return Err(invalid(format!("refusing non-loopback peer {peer}")));
        }
        let mut conn = Connection {
            stream,
            decoder: FrameDecoder::new(local.max_frame_bytes.max(1)),
            ack_window: AckWindow::new(DEFAULT_ACK_CAPACITY, 0),
            heartbeat: Heartbeat::new(DEFAULT_HEARTBEAT_INTERVAL_MS, 0),
            negotiated: Negotiated {
                version: 0,
                capabilities: BTreeSet::new(),
                max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
            },
            remote_peer_id: String::new(),
            pending: Vec::new(),
            closed: false,
        };
        let hello_payload = serde_json::to_vec(&HelloWire::from(local))
            .map_err(|e| invalid(format!("hello encode: {e}")))?;
        if initiator {
            conn.send_raw(MessageKind::Hello, hello_payload, 0)?;
            let frame = conn.recv_frame(timeout)?;
            if frame.kind != MessageKind::HelloAck {
                return Err(invalid(format!(
                    "expected HelloAck, got {:?}",
                    frame.kind
                )));
            }
            conn.finish_negotiation(local, required, &frame.payload)?;
        } else {
            let frame = conn.recv_frame(timeout)?;
            if frame.kind != MessageKind::Hello {
                return Err(invalid(format!("expected Hello, got {:?}", frame.kind)));
            }
            conn.finish_negotiation(local, required, &frame.payload)?;
            conn.send_raw(MessageKind::HelloAck, hello_payload, 0)?;
        }
        Ok(conn)
    }

    fn finish_negotiation(
        &mut self,
        local: &Hello,
        required: &[&str],
        payload: &[u8],
    ) -> HResult<()> {
        let wire: HelloWire = serde_json::from_slice(payload)
            .map_err(|e| invalid(format!("hello decode: {e}")))?;
        let remote: Hello = wire.into();
        self.remote_peer_id = remote.peer_id.clone();
        self.negotiated = negotiate(local, &remote, required)?;
        // From here the smaller negotiated cap governs both
        // directions; the decoder is rebuilt empty (the hello
        // frame was fully consumed, sequence expectation is
        // re-seeded by the next frame the peer sends, which
        // the ack window on their side numbers from 1).
        self.decoder = FrameDecoder::new(self.negotiated.max_frame_bytes);
        Ok(())
    }

    pub fn negotiated(&self) -> &Negotiated {
        &self.negotiated
    }

    pub fn remote_peer_id(&self) -> &str {
        &self.remote_peer_id
    }

    pub fn peer_addr(&self) -> HResult<SocketAddr> {
        Ok(self.stream.peer_addr()?)
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Unacked ack-required frames currently in flight.
    pub fn in_flight(&self) -> usize {
        self.ack_window.in_flight()
    }

    /// Sequences whose ack is overdue at `now_ms`; the caller
    /// decides retransmit vs declare-dead (payloads are not
    /// retained by this host, so retransmission means the
    /// caller re-sends the operation — at-least-once, matching
    /// the journal's exactly-once commit rule).
    pub fn overdue_acks(&self, now_ms: u64, ack_timeout_ms: u64) -> Vec<u64> {
        self.ack_window.overdue(now_ms, ack_timeout_ms)
    }

    pub fn liveness(&self, now_ms: u64) -> Liveness {
        self.heartbeat.liveness(now_ms)
    }

    fn send_raw(&mut self, kind: MessageKind, payload: Vec<u8>, now_ms: u64) -> HResult<u64> {
        if self.closed {
            return Err(HostTransportError::Closed);
        }
        let seq = self.ack_window.record_sent(kind, now_ms)?;
        let frame = Frame { kind, seq, payload };
        let bytes = frame.encode(self.negotiated.max_frame_bytes)?;
        self.stream.write_all(&bytes)?;
        self.stream.flush()?;
        Ok(seq)
    }

    /// Send one framed message; returns its sequence number.
    /// Ack-required kinds (ClaimGrant, ResultReport, Cancel,
    /// Goodbye) occupy the ack window until the peer's
    /// cumulative ack retires them; a full window is an error,
    /// never a silent drop.
    pub fn send(&mut self, kind: MessageKind, payload: Vec<u8>, now_ms: u64) -> HResult<u64> {
        if matches!(kind, MessageKind::Hello | MessageKind::HelloAck) {
            return Err(invalid("hello frames are handshake-only"));
        }
        self.send_raw(kind, payload, now_ms)
    }

    /// Send a heartbeat if one is due at `now_ms`.
    pub fn heartbeat_if_due(&mut self, now_ms: u64) -> HResult<bool> {
        if !self.heartbeat.due_to_send(now_ms) {
            return Ok(false);
        }
        self.send_raw(MessageKind::Heartbeat, Vec::new(), now_ms)?;
        self.heartbeat.note_sent(now_ms);
        Ok(true)
    }

    fn recv_frame(&mut self, timeout: Duration) -> HResult<Frame> {
        if let Some(frame) = self.pending.pop() {
            return Ok(frame);
        }
        let deadline = Instant::now() + timeout;
        let mut buf = [0u8; 16 * 1024];
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(HostTransportError::Timeout);
            }
            self.stream
                .set_read_timeout(Some(remaining.min(Duration::from_millis(READ_POLL_MS))))?;
            match self.stream.read(&mut buf) {
                Ok(0) => {
                    self.closed = true;
                    return Err(HostTransportError::Closed);
                }
                Ok(n) => {
                    let mut frames = self.decoder.feed(&buf[..n])?;
                    if frames.is_empty() {
                        continue;
                    }
                    let first = frames.remove(0);
                    // Keep arrival order for the rest.
                    frames.reverse();
                    self.pending.extend(frames);
                    return Ok(first);
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut =>
                {
                    continue;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Receive the next application frame within `timeout`.
    /// Ack frames are consumed internally (retiring the ack
    /// window) and heartbeats update liveness; neither is
    /// returned. Ack-required frames are acknowledged
    /// cumulatively before being handed to the caller.
    /// `Ok(None)` means the deadline passed with no frame.
    pub fn recv(&mut self, timeout: Duration, now_ms: u64) -> HResult<Option<Frame>> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            let frame = match self.recv_frame(remaining) {
                Ok(f) => f,
                Err(HostTransportError::Timeout) => return Ok(None),
                Err(e) => return Err(e),
            };
            self.heartbeat.note_received(now_ms);
            match frame.kind {
                MessageKind::Ack => {
                    if frame.payload.len() == 8 {
                        let mut b = [0u8; 8];
                        b.copy_from_slice(&frame.payload);
                        self.ack_window.acknowledge(u64::from_le_bytes(b));
                    }
                    continue;
                }
                MessageKind::Heartbeat => continue,
                MessageKind::Goodbye => {
                    self.ack_frame(frame.seq, now_ms)?;
                    self.closed = true;
                    return Err(HostTransportError::Closed);
                }
                kind => {
                    if kind.requires_ack() {
                        self.ack_frame(frame.seq, now_ms)?;
                    }
                    return Ok(Some(frame));
                }
            }
        }
    }

    fn ack_frame(&mut self, seq: u64, now_ms: u64) -> HResult<()> {
        self.send_raw(MessageKind::Ack, seq.to_le_bytes().to_vec(), now_ms)?;
        Ok(())
    }

    /// Graceful close: send Goodbye (ack-required) and shut
    /// the socket down. The peer's ack is not awaited; the
    /// caller may `recv` briefly first if it needs it.
    pub fn goodbye(&mut self, now_ms: u64) -> HResult<()> {
        if !self.closed {
            let _ = self.send_raw(MessageKind::Goodbye, Vec::new(), now_ms);
            self.closed = true;
        }
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
        Ok(())
    }
}

/// True for addresses this host will ever bind or dial.
pub fn is_loopback_addr(addr: SocketAddr) -> bool {
    matches!(addr.ip(), IpAddr::V4(v4) if v4.is_loopback())
        || matches!(addr.ip(), IpAddr::V6(v6) if v6.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn hello(peer: &str) -> Hello {
        Hello {
            min_version: 1,
            max_version: 1,
            peer_id: peer.to_string(),
            capabilities: ["claim".to_string(), "report".to_string()]
                .into_iter()
                .collect(),
            max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
        }
    }

    #[test]
    fn non_loopback_bind_and_connect_are_refused() {
        assert!(bind_loopback("0.0.0.0", 9_999).is_err());
        assert!(bind_loopback("192.168.1.10", 9_999).is_err());
        assert!(bind_loopback("127.0.0.1", 0).is_err());
        let remote: SocketAddr = "10.0.0.5:9999".parse().unwrap();
        assert!(connect_loopback(remote, &hello("a"), &[], Duration::from_millis(50)).is_err());
        assert!(!is_loopback_addr(remote));
    }

    #[test]
    fn ephemeral_bind_is_loopback() {
        let listener = bind_ephemeral_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        assert_ne!(addr.port(), 0);
        assert!(is_loopback_addr(addr));
    }

    #[test]
    fn handshake_claim_grant_ack_and_goodbye_round_trip() {
        let listener = bind_ephemeral_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let mut conn = listener
                .accept_hello(&hello("coordinator"), &["claim"], Duration::from_secs(5))
                .unwrap();
            assert_eq!(conn.remote_peer_id(), "worker-1");
            assert!(conn.negotiated().capabilities.contains("claim"));
            let req = conn.recv(Duration::from_secs(5), 10).unwrap().unwrap();
            assert_eq!(req.kind, MessageKind::ClaimRequest);
            assert_eq!(req.payload, b"slots=1");
            conn.send(MessageKind::ClaimGrant, b"job-1".to_vec(), 11)
                .unwrap();
            assert_eq!(conn.in_flight(), 1);
            // The client's ack + result report arrive; ack is
            // consumed internally, report is returned and acked.
            let report = conn.recv(Duration::from_secs(5), 12).unwrap().unwrap();
            assert_eq!(report.kind, MessageKind::ResultReport);
            assert_eq!(conn.in_flight(), 0, "cumulative ack retired the grant");
            // Goodbye surfaces as Closed.
            assert!(matches!(
                conn.recv(Duration::from_secs(5), 13),
                Err(HostTransportError::Closed)
            ));
        });
        let mut client =
            connect_loopback(addr, &hello("worker-1"), &["claim"], Duration::from_secs(5))
                .unwrap();
        assert_eq!(client.remote_peer_id(), "coordinator");
        client
            .send(MessageKind::ClaimRequest, b"slots=1".to_vec(), 10)
            .unwrap();
        let grant = client.recv(Duration::from_secs(5), 11).unwrap().unwrap();
        assert_eq!(grant.kind, MessageKind::ClaimGrant);
        assert_eq!(grant.payload, b"job-1");
        client
            .send(MessageKind::ResultReport, b"done".to_vec(), 12)
            .unwrap();
        assert_eq!(client.in_flight(), 1);
        // Server acks the report; a following recv times out
        // cleanly and the ack has been consumed by then.
        assert!(client.recv(Duration::from_millis(300), 12).unwrap().is_none());
        assert_eq!(client.in_flight(), 0);
        client.goodbye(13).unwrap();
        server.join().unwrap();
    }

    #[test]
    fn required_capability_mismatch_fails_closed() {
        let listener = bind_ephemeral_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            listener.accept_hello(
                &hello("coordinator"),
                &["teleport"],
                Duration::from_secs(5),
            )
        });
        let client =
            connect_loopback(addr, &hello("worker-1"), &[], Duration::from_secs(5));
        assert!(client.is_err(), "no half-open session on mismatch");
        assert!(server.join().unwrap().is_err());
    }

    #[test]
    fn corrupt_bytes_are_rejected_not_resynced() {
        let listener = bind_ephemeral_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            listener.accept_hello(&hello("coordinator"), &[], Duration::from_secs(5))
        });
        let mut raw = TcpStream::connect(addr).unwrap();
        raw.write_all(b"this is not a frame at all......").unwrap();
        raw.flush().unwrap();
        let result = server.join().unwrap();
        assert!(matches!(result, Err(HostTransportError::Protocol(_))));
    }

    #[test]
    fn heartbeat_frames_are_consumed_and_liveness_tracks() {
        let listener = bind_ephemeral_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let mut conn = listener
                .accept_hello(&hello("coordinator"), &[], Duration::from_secs(5))
                .unwrap();
            // Only a heartbeat arrives: recv times out, but
            // liveness was refreshed at the injected time.
            assert!(conn.recv(Duration::from_millis(400), 100_000).unwrap().is_none());
            assert_eq!(conn.liveness(100_000), Liveness::Alive);
            assert_eq!(conn.liveness(100_000 + 60_000), Liveness::Dead);
        });
        let mut client =
            connect_loopback(addr, &hello("worker-1"), &[], Duration::from_secs(5)).unwrap();
        // Force a heartbeat regardless of the due check by
        // using a far-future injected clock.
        assert!(client.heartbeat_if_due(1_000_000).unwrap());
        server.join().unwrap();
        client.goodbye(1_000_001).unwrap();
    }
}
