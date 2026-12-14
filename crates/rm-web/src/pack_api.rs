//! Mega pack (Plan 3 domain F): JS/TS API surface model, ABI
//! version negotiation, deep links, browser-editor review
//! model, deterministic frame-hash model. Pure validation; the
//! real JS host lives in `web/src/`. Covers F01 WASM core ABI,
//! F04 JS/TS API, F06 browser editor review, F19 test matrix
//! fixtures, D03/D04/D45 identity/command/compatibility.

/// ABI negotiation (F01/D20/D45): host offers versions, core
/// picks the highest mutually supported; major mismatch is a
/// typed refusal, never a silent mis-call.
pub fn negotiate_abi(host_versions: &[u32], core_versions: &[u32]) -> Result<u32, &'static str> {
    host_versions
        .iter()
        .filter(|v| core_versions.contains(v))
        .max()
        .copied()
        .ok_or("ABI_NO_COMMON_VERSION")
}

/// Command envelope validation for the JSON bridge (D04):
/// known command, bounded payload, monotonic sequence so stale
/// responses can be dropped (D40).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEnvelope {
    pub seq: u64,
    pub command: String,
    pub payload_bytes: usize,
}

pub const MAX_COMMAND_PAYLOAD_BYTES: usize = 1_048_576;

/// Live bridge commands `runtime::WebRuntime::handle`
/// actually dispatches (Phase C reconciliation: the earlier
/// model list named `evaluate_frame`/`seek`/`play`/`pause`/
/// `set_quality`/`set_captions`, which are player-level
/// actions in `web/src/player.js`, not bridge commands).
/// Pack commands (`register_pack_commands::PACK_COMMANDS`)
/// are additionally accepted by [`CommandGate`].
pub const KNOWN_COMMANDS: &[&str] = &[
    "capabilities",
    "load_project",
    "evaluate",
    "set_parameter",
    "get_state",
    "hash_bytes",
    "three_convert",
    "run_script",
    "check_script",
    "dispose",
];

#[derive(Debug, Clone, Default)]
pub struct CommandGate {
    last_seq: Option<u64>,
    pub accepted: u64,
    pub rejected: u64,
}

impl CommandGate {
    pub fn check(&mut self, env: &CommandEnvelope) -> Result<(), &'static str> {
        let verdict = (|| {
            if !KNOWN_COMMANDS.contains(&env.command.as_str())
                && !crate::register_pack_commands::is_pack_command(&env.command)
            {
                return Err("API_UNKNOWN_COMMAND");
            }
            if env.payload_bytes > MAX_COMMAND_PAYLOAD_BYTES {
                return Err("API_PAYLOAD_TOO_LARGE");
            }
            if let Some(last) = self.last_seq {
                if env.seq <= last {
                    return Err("API_STALE_SEQUENCE");
                }
            }
            Ok(())
        })();
        match verdict {
            Ok(()) => {
                self.last_seq = Some(env.seq);
                self.accepted += 1;
                Ok(())
            }
            Err(e) => {
                self.rejected += 1;
                Err(e)
            }
        }
    }
}

/// Stable scene/entity identity rules (D03): URL-safe ids so
/// deep links and embed messages can carry them unescaped.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !id.starts_with('.')
        && !id.contains("..")
}

/// Deep-link model (F05): `#scene=<id>&t=<seconds>&lang=<tag>`
/// parsed into typed fields; unknown keys ignored, bad values
/// rejected individually rather than failing the whole link.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeepLink {
    pub scene: Option<String>,
    pub at_seconds: Option<f32>,
    pub lang: Option<String>,
    pub captions: Option<bool>,
}

pub fn parse_deep_link(hash: &str) -> DeepLink {
    let mut link = DeepLink::default();
    let body = hash.trim_start_matches('#');
    for pair in body.split('&') {
        let mut parts = pair.splitn(2, '=');
        let (key, value) = match (parts.next(), parts.next()) {
            (Some(k), Some(v)) => (k, v),
            _ => continue,
        };
        match key {
            "scene" if valid_id(value) => link.scene = Some(value.to_string()),
            "t" => {
                if let Ok(t) = value.parse::<f32>() {
                    if t.is_finite() && t >= 0.0 {
                        link.at_seconds = Some(t);
                    }
                }
            }
            "lang" if !value.is_empty() && value.len() <= 35 => link.lang = Some(value.to_string()),
            "captions" => {
                link.captions = match value {
                    "1" | "true" | "on" => Some(true),
                    "0" | "false" | "off" => Some(false),
                    _ => None,
                }
            }
            _ => {}
        }
    }
    link
}

pub fn format_deep_link(link: &DeepLink) -> String {
    let mut parts = Vec::new();
    if let Some(scene) = &link.scene {
        parts.push(format!("scene={scene}"));
    }
    if let Some(t) = link.at_seconds {
        parts.push(format!("t={t:.3}"));
    }
    if let Some(lang) = &link.lang {
        parts.push(format!("lang={lang}"));
    }
    if let Some(c) = link.captions {
        parts.push(format!("captions={}", if c { 1 } else { 0 }));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("#{}", parts.join("&"))
    }
}

/// Parameter value validation for set_parameter (F04/D09):
/// finite numbers only, bounded strings, no nested payloads.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterValue {
    Number(f64),
    Bool(bool),
    Text(String),
    Color([u8; 4]),
}

pub fn validate_parameter(name: &str, value: &ParameterValue) -> Result<(), &'static str> {
    if !valid_id(name) {
        return Err("API_PARAMETER_NAME");
    }
    match value {
        ParameterValue::Number(n) if !n.is_finite() => Err("API_PARAMETER_NOT_FINITE"),
        ParameterValue::Text(s) if s.len() > 4096 => Err("API_PARAMETER_TOO_LONG"),
        _ => Ok(()),
    }
}

// ---- Browser-editor review model (F06) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewState {
    Open,
    Resolved,
    WontFix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewComment {
    pub id: String,
    pub scene_id: String,
    pub at_ms: u64,
    pub author: String,
    pub text: String,
    pub state: ReviewState,
}

/// Time-anchored review comments for the browser editor;
/// resolution is explicit and reopening is allowed (D19).
#[derive(Debug, Clone, Default)]
pub struct ReviewThread {
    pub comments: Vec<ReviewComment>,
}

impl ReviewThread {
    pub fn add(&mut self, comment: ReviewComment) -> Result<(), &'static str> {
        if !valid_id(&comment.id) || !valid_id(&comment.scene_id) {
            return Err("REVIEW_BAD_ID");
        }
        if comment.text.trim().is_empty() || comment.text.len() > 2000 {
            return Err("REVIEW_BAD_TEXT");
        }
        if self.comments.iter().any(|c| c.id == comment.id) {
            return Err("REVIEW_DUPLICATE_ID");
        }
        self.comments.push(comment);
        self.comments.sort_by_key(|c| (c.at_ms, c.id.clone()));
        Ok(())
    }
    pub fn set_state(&mut self, id: &str, state: ReviewState) -> bool {
        match self.comments.iter_mut().find(|c| c.id == id) {
            Some(c) => {
                c.state = state;
                true
            }
            None => false,
        }
    }
    pub fn open_count(&self) -> usize {
        self.comments
            .iter()
            .filter(|c| c.state == ReviewState::Open)
            .count()
    }
    pub fn at_time(&self, position_ms: u64, window_ms: u64) -> Vec<&ReviewComment> {
        self.comments
            .iter()
            .filter(|c| c.at_ms.abs_diff(position_ms) <= window_ms)
            .collect()
    }
}

// ---- Deterministic fixture hashing (F19/D11/D23) ----

/// FNV-1a 64-bit over bytes: stable across native/WASM for
/// golden-fixture comparison of draw lists / state snapshots.
/// NOT cryptographic; content integrity uses SHA-256 elsewhere.
pub fn fixture_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn fixture_hash_hex(bytes: &[u8]) -> String {
    format!("{:016x}", fixture_hash(bytes))
}

/// Golden-fixture verdict: exact match required; a mismatch
/// reports both hashes so CI output is actionable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureVerdict {
    Match,
    Mismatch { expected: String, actual: String },
}

pub fn check_fixture(expected_hex: &str, actual_bytes: &[u8]) -> FixtureVerdict {
    let actual = fixture_hash_hex(actual_bytes);
    if actual == expected_hex {
        FixtureVerdict::Match
    } else {
        FixtureVerdict::Mismatch {
            expected: expected_hex.to_string(),
            actual,
        }
    }
}

/// Public API surface inventory (F04/D45): the stable surface
/// is enumerated so accidental additions/removals are visible
/// in review. Deprecation needs a window (D46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiStability {
    Stable,
    Experimental,
    Deprecated { remove_in_major: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiEntry {
    pub name: &'static str,
    pub since_major: u32,
    pub stability: ApiStability,
}

pub const PUBLIC_API: &[ApiEntry] = &[
    ApiEntry {
        name: "createRuntime",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "createPlayer",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.load",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.play",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.pause",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.seek",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.setParameter",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.dispose",
        since_major: 1,
        stability: ApiStability::Stable,
    },
    ApiEntry {
        name: "runtime.enterXr",
        since_major: 1,
        stability: ApiStability::Experimental,
    },
    ApiEntry {
        name: "runtime.streamPreview",
        since_major: 1,
        stability: ApiStability::Experimental,
    },
];

pub fn api_entry(name: &str) -> Option<&'static ApiEntry> {
    PUBLIC_API.iter().find(|e| e.name == name)
}

/// True when removing `name` in `major` respects deprecation:
/// stable entries can never be removed silently.
pub fn removal_allowed(name: &str, major: u32) -> bool {
    match api_entry(name) {
        None => false,
        Some(entry) => match entry.stability {
            ApiStability::Stable => false,
            ApiStability::Experimental => true,
            ApiStability::Deprecated { remove_in_major } => major >= remove_in_major,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_negotiation() {
        assert_eq!(negotiate_abi(&[1, 2], &[2, 3]), Ok(2));
        assert_eq!(negotiate_abi(&[1], &[2]), Err("ABI_NO_COMMON_VERSION"));
        assert!(negotiate_abi(&[], &[1]).is_err());
    }

    #[test]
    fn command_gate_sequence_and_payload() {
        let mut gate = CommandGate::default();
        let env = |seq, command: &str, payload_bytes| CommandEnvelope {
            seq,
            command: command.into(),
            payload_bytes,
        };
        assert!(gate.check(&env(1, "evaluate", 10)).is_ok());
        assert_eq!(
            gate.check(&env(1, "get_state", 10)),
            Err("API_STALE_SEQUENCE")
        );
        assert_eq!(gate.check(&env(2, "rm_rf", 10)), Err("API_UNKNOWN_COMMAND"));
        assert_eq!(
            gate.check(&env(2, "load_project", MAX_COMMAND_PAYLOAD_BYTES + 1)),
            Err("API_PAYLOAD_TOO_LARGE")
        );
        assert!(gate.check(&env(2, "pack_select_tier", 10)).is_ok());
        assert_eq!((gate.accepted, gate.rejected), (2, 3));
    }

    #[test]
    fn id_rules() {
        assert!(valid_id("hero-01.scene"));
        assert!(!valid_id(""));
        assert!(!valid_id("../etc"));
        assert!(!valid_id("a b"));
        assert!(!valid_id(".hidden"));
    }

    #[test]
    fn deep_link_round_trip_and_rejects_bad() {
        let link = parse_deep_link("#scene=intro&t=12.5&lang=bn&captions=1&junk=x");
        assert_eq!(link.scene.as_deref(), Some("intro"));
        assert_eq!(link.at_seconds, Some(12.5));
        assert_eq!(link.lang.as_deref(), Some("bn"));
        assert_eq!(link.captions, Some(true));
        assert_eq!(parse_deep_link(&format_deep_link(&link)), link);
        let bad = parse_deep_link("#scene=../x&t=-3&captions=maybe");
        assert_eq!(bad, DeepLink::default());
        assert_eq!(format_deep_link(&DeepLink::default()), "");
    }

    #[test]
    fn parameter_validation() {
        assert!(validate_parameter("speed", &ParameterValue::Number(1.5)).is_ok());
        assert_eq!(
            validate_parameter("speed", &ParameterValue::Number(f64::NAN)),
            Err("API_PARAMETER_NOT_FINITE")
        );
        assert!(validate_parameter("bad name", &ParameterValue::Bool(true)).is_err());
    }

    #[test]
    fn review_thread_lifecycle() {
        let mut thread = ReviewThread::default();
        let comment = |id: &str, at_ms| ReviewComment {
            id: id.into(),
            scene_id: "intro".into(),
            at_ms,
            author: "reviewer".into(),
            text: "check timing".into(),
            state: ReviewState::Open,
        };
        thread.add(comment("c2", 2000)).unwrap();
        thread.add(comment("c1", 1000)).unwrap();
        assert_eq!(thread.comments[0].id, "c1"); // sorted by time
        assert!(thread.add(comment("c1", 3000)).is_err());
        assert_eq!(thread.open_count(), 2);
        assert!(thread.set_state("c1", ReviewState::Resolved));
        assert_eq!(thread.open_count(), 1);
        assert_eq!(thread.at_time(1100, 500).len(), 1);
        assert!(!thread.set_state("nope", ReviewState::Resolved));
    }

    #[test]
    fn fixture_hash_stable_and_verdict() {
        // FNV-1a reference values.
        assert_eq!(fixture_hash_hex(b""), "cbf29ce484222325");
        assert_eq!(fixture_hash_hex(b"a"), "af63dc4c8601ec8c");
        assert_eq!(
            check_fixture("af63dc4c8601ec8c", b"a"),
            FixtureVerdict::Match
        );
        match check_fixture("0000000000000000", b"a") {
            FixtureVerdict::Mismatch { actual, .. } => assert_eq!(actual, "af63dc4c8601ec8c"),
            FixtureVerdict::Match => panic!("must mismatch"),
        }
    }

    #[test]
    fn api_surface_stability_rules() {
        assert_eq!(
            api_entry("createRuntime").unwrap().stability,
            ApiStability::Stable
        );
        assert!(!removal_allowed("createRuntime", 99));
        assert!(removal_allowed("runtime.enterXr", 1));
        assert!(!removal_allowed("doesNotExist", 99));
    }
}
