//! Mega pack (Plan 3 domain F): embed protocol, security/CSP,
//! Three.js migration report model, deployment/observability.
//! Pure validation logic; no DOM, no network. Covers F05 embed,
//! F12 security and CSP, F13 Three.js migration, F20 deployment
//! and observability (telemetry redaction, error taxonomy).

/// Embed message protocol version. Host and player must agree
/// on the major version; minors are additive (D20/D45).
pub const EMBED_PROTOCOL_MAJOR: u32 = 1;
pub const EMBED_PROTOCOL_MINOR: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbedCommand {
    Play,
    Pause,
    SeekMs(u64),
    SetVolume(u8), // percent 0..=100, integer on the wire
    SetCaptions(bool),
    RequestState,
    Dispose,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedMessage {
    pub protocol_major: u32,
    pub protocol_minor: u32,
    /// Per-embed nonce issued by the player at handshake; every
    /// command must echo it (anti-spoofing between frames).
    pub nonce: String,
    pub command: EmbedCommand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbedPolicy {
    /// Exact origins allowed to command the player. "*" is
    /// rejected at construction time for command channels.
    pub allowed_origins: Vec<String>,
    pub expected_nonce: String,
    pub allow_autoplay_command: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmbedVerdict {
    Accept,
    Reject(&'static str),
}

impl EmbedPolicy {
    pub fn new(
        allowed_origins: Vec<String>,
        expected_nonce: String,
    ) -> Result<EmbedPolicy, &'static str> {
        if allowed_origins.iter().any(|o| o == "*" || o.is_empty()) {
            return Err("EMBED_WILDCARD_ORIGIN");
        }
        if expected_nonce.len() < 8 {
            return Err("EMBED_NONCE_TOO_SHORT");
        }
        Ok(EmbedPolicy {
            allowed_origins,
            expected_nonce,
            allow_autoplay_command: false,
        })
    }

    /// Validate one inbound message. Origin must match exactly
    /// (scheme+host+port as supplied by the browser event).
    pub fn validate(&self, origin: &str, msg: &EmbedMessage) -> EmbedVerdict {
        if !self.allowed_origins.iter().any(|o| o == origin) {
            return EmbedVerdict::Reject("EMBED_ORIGIN_DENIED");
        }
        if msg.protocol_major != EMBED_PROTOCOL_MAJOR {
            return EmbedVerdict::Reject("EMBED_PROTOCOL_MAJOR");
        }
        if msg.nonce != self.expected_nonce {
            return EmbedVerdict::Reject("EMBED_NONCE_MISMATCH");
        }
        match msg.command {
            EmbedCommand::Play if !self.allow_autoplay_command => {
                // Play from an embed is allowed only when the
                // host opted in; otherwise user gesture required.
                EmbedVerdict::Reject("EMBED_AUTOPLAY_DENIED")
            }
            EmbedCommand::SetVolume(v) if v > 100 => EmbedVerdict::Reject("EMBED_VOLUME_RANGE"),
            _ => EmbedVerdict::Accept,
        }
    }
}

/// Outbound player events (player -> host). State snapshots are
/// data, never functions/DOM nodes across the boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmbedEvent {
    Ready {
        duration_ms: u64,
    },
    StateChanged {
        state: &'static str,
        position_ms: u64,
    },
    Caption {
        text: String,
    },
    Error {
        code: &'static str,
        message: String,
    },
    Disposed,
}

impl EmbedEvent {
    pub fn name(&self) -> &'static str {
        match self {
            EmbedEvent::Ready { .. } => "ready",
            EmbedEvent::StateChanged { .. } => "state",
            EmbedEvent::Caption { .. } => "caption",
            EmbedEvent::Error { .. } => "error",
            EmbedEvent::Disposed => "disposed",
        }
    }
}

/// iframe sandbox tokens for an embedded player (F12): the
/// minimum set; scripts+same-origin together would let the
/// frame remove its own sandbox, so that pair is refused.
pub fn sandbox_tokens(
    scripts: bool,
    same_origin: bool,
    fullscreen: bool,
    autoplay: bool,
) -> Result<String, &'static str> {
    if scripts && same_origin {
        return Err("EMBED_SANDBOX_ESCAPE");
    }
    let mut tokens = Vec::new();
    if scripts {
        tokens.push("allow-scripts");
    }
    if same_origin {
        tokens.push("allow-same-origin");
    }
    if fullscreen {
        tokens.push("allow-fullscreen");
    }
    if autoplay {
        tokens.push("allow-autoplay");
    }
    Ok(tokens.join(" "))
}

/// Permissions-Policy / iframe `allow` attribute builder.
pub fn allow_attribute(fullscreen: bool, autoplay: bool, xr: bool, camera: bool) -> String {
    let mut parts = Vec::new();
    if fullscreen {
        parts.push("fullscreen");
    }
    if autoplay {
        parts.push("autoplay");
    }
    if xr {
        parts.push("xr-spatial-tracking");
    }
    if camera {
        parts.push("camera");
    }
    parts.join("; ")
}

// ---- CSP model (F12) ----

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CspPolicy {
    pub default_src: Vec<String>,
    pub script_src: Vec<String>,
    pub worker_src: Vec<String>,
    pub connect_src: Vec<String>,
    pub img_src: Vec<String>,
    pub media_src: Vec<String>,
    pub frame_ancestors: Vec<String>,
}

impl CspPolicy {
    /// Baseline for a self-hosted player: WASM needs
    /// 'wasm-unsafe-eval' in script-src; no 'unsafe-eval',
    /// no inline scripts, framing only by listed ancestors.
    pub fn player_baseline(asset_origin: &str, frame_ancestors: Vec<String>) -> CspPolicy {
        CspPolicy {
            default_src: vec!["'none'".into()],
            script_src: vec!["'self'".into(), "'wasm-unsafe-eval'".into()],
            worker_src: vec!["'self'".into(), "blob:".into()],
            connect_src: vec!["'self'".into(), asset_origin.into()],
            img_src: vec![
                "'self'".into(),
                asset_origin.into(),
                "data:".into(),
                "blob:".into(),
            ],
            media_src: vec!["'self'".into(), asset_origin.into(), "blob:".into()],
            frame_ancestors,
        }
    }
    pub fn header(&self) -> String {
        let dir = |name: &str, values: &[String]| {
            if values.is_empty() {
                format!("{name} 'none'")
            } else {
                format!("{name} {}", values.join(" "))
            }
        };
        [
            dir("default-src", &self.default_src),
            dir("script-src", &self.script_src),
            dir("worker-src", &self.worker_src),
            dir("connect-src", &self.connect_src),
            dir("img-src", &self.img_src),
            dir("media-src", &self.media_src),
            dir("frame-ancestors", &self.frame_ancestors),
        ]
        .join("; ")
    }
    /// Findings that weaken the baseline (empty = clean).
    pub fn audit(&self) -> Vec<&'static str> {
        let mut findings = Vec::new();
        let all: Vec<&String> = [
            &self.default_src,
            &self.script_src,
            &self.worker_src,
            &self.connect_src,
            &self.img_src,
            &self.media_src,
            &self.frame_ancestors,
        ]
        .iter()
        .flat_map(|v| v.iter())
        .collect();
        if all.iter().any(|v| v.as_str() == "'unsafe-eval'") {
            findings.push("CSP_UNSAFE_EVAL");
        }
        if self.script_src.iter().any(|v| v == "'unsafe-inline'") {
            findings.push("CSP_UNSAFE_INLINE_SCRIPT");
        }
        if all.iter().any(|v| v.as_str() == "*") {
            findings.push("CSP_WILDCARD");
        }
        if self.frame_ancestors.is_empty() {
            findings.push("CSP_FRAME_ANCESTORS_MISSING");
        }
        findings
    }
}

/// Trust level of a scene/script source (F12/D14): untrusted
/// scenes get no network, no eval, bounded assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustLevel {
    FirstParty,
    Partner,
    Untrusted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneCapabilities {
    pub network_fetch: bool,
    pub script_eval: bool,
    pub max_asset_bytes: u64,
    pub max_entities: u32,
    pub telemetry: bool,
}

pub fn capabilities_for(trust: TrustLevel) -> SceneCapabilities {
    match trust {
        TrustLevel::FirstParty => SceneCapabilities {
            network_fetch: true,
            script_eval: true,
            max_asset_bytes: 512 * 1024 * 1024,
            max_entities: 100_000,
            telemetry: true,
        },
        TrustLevel::Partner => SceneCapabilities {
            network_fetch: true,
            script_eval: false,
            max_asset_bytes: 128 * 1024 * 1024,
            max_entities: 20_000,
            telemetry: true,
        },
        TrustLevel::Untrusted => SceneCapabilities {
            network_fetch: false,
            script_eval: false,
            max_asset_bytes: 16 * 1024 * 1024,
            max_entities: 2_000,
            telemetry: false,
        },
    }
}

// ---- Three.js migration report (F13) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationSupport {
    Supported,
    Partial,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationItem {
    pub three_feature: String,
    pub support: MigrationSupport,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MigrationReport {
    pub items: Vec<MigrationItem>,
}

impl MigrationReport {
    pub fn coverage(&self) -> f32 {
        if self.items.is_empty() {
            return 1.0;
        }
        let score: f32 = self
            .items
            .iter()
            .map(|i| match i.support {
                MigrationSupport::Supported => 1.0,
                MigrationSupport::Partial => 0.5,
                MigrationSupport::Unsupported => 0.0,
            })
            .sum();
        score / self.items.len() as f32
    }
    pub fn blockers(&self) -> Vec<&MigrationItem> {
        self.items
            .iter()
            .filter(|i| i.support == MigrationSupport::Unsupported)
            .collect()
    }
    /// Known mapping table (model data; conversion itself is
    /// the existing converter's job, not this pack's).
    pub fn known_mappings() -> Vec<MigrationItem> {
        let item = |f: &str, s: MigrationSupport, n: &str| MigrationItem {
            three_feature: f.into(),
            support: s,
            note: n.into(),
        };
        vec![
            item(
                "Scene/Group/Object3D",
                MigrationSupport::Supported,
                "scene graph nodes",
            ),
            item(
                "PerspectiveCamera",
                MigrationSupport::Supported,
                "fov/near/far mapped",
            ),
            item(
                "Mesh + BufferGeometry",
                MigrationSupport::Partial,
                "indexed triangles; morphs partial",
            ),
            item(
                "MeshStandardMaterial",
                MigrationSupport::Partial,
                "PBR factors; custom onBeforeCompile unsupported",
            ),
            item(
                "ShaderMaterial/GLSL",
                MigrationSupport::Unsupported,
                "no arbitrary GLSL; rewrite as RMScript/material",
            ),
            item(
                "AnimationMixer/clips",
                MigrationSupport::Partial,
                "keyframe tracks mapped; blending partial",
            ),
            item(
                "Points/particles",
                MigrationSupport::Partial,
                "capped by quality tier",
            ),
            item(
                "Post-processing EffectComposer",
                MigrationSupport::Unsupported,
                "use built-in post chain",
            ),
            item(
                "Raycaster picking",
                MigrationSupport::Supported,
                "sphere/model picking in pack_player",
            ),
            item(
                "OrbitControls",
                MigrationSupport::Supported,
                "host-side camera control",
            ),
        ]
    }
}

// ---- Deployment & observability (F20) ----

/// Cache-Control model for static hosting/CDN (F20/D33):
/// fingerprinted assets immutable, HTML revalidated, manifest
/// short-lived so new deploys are seen quickly.
pub fn cache_control(path: &str, fingerprinted: bool) -> &'static str {
    if fingerprinted {
        "public, max-age=31536000, immutable"
    } else if path.ends_with(".html") {
        "no-cache"
    } else if path.ends_with("manifest.json") || path.ends_with(".webmanifest") {
        "public, max-age=300"
    } else if path.ends_with(".wasm") {
        "public, max-age=86400"
    } else {
        "public, max-age=3600"
    }
}

/// Telemetry event with privacy redaction (D36/D44): scene
/// names, URLs with query strings, and user text never leave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub name: String,
    pub tier: String,
    pub quality: String,
    pub error_code: Option<String>,
    pub duration_bucket_ms: u64,
}

pub fn duration_bucket(ms: u64) -> u64 {
    match ms {
        0..=99 => 100,
        100..=499 => 500,
        500..=999 => 1_000,
        1000..=4999 => 5_000,
        _ => 30_000,
    }
}

pub fn telemetry_event(
    name: &str,
    tier: &str,
    quality: &str,
    error_code: Option<&str>,
    duration_ms: u64,
    opt_in: bool,
) -> Option<TelemetryEvent> {
    if !opt_in {
        return None;
    }
    // Only allowlisted event names; anything else is dropped
    // rather than forwarded with unknown payload semantics.
    const ALLOWED: &[&str] = &[
        "player_ready",
        "player_error",
        "tier_selected",
        "asset_failed",
    ];
    if !ALLOWED.contains(&name) {
        return None;
    }
    Some(TelemetryEvent {
        name: name.into(),
        tier: tier.into(),
        quality: quality.into(),
        error_code: error_code.map(|c| c.into()),
        duration_bucket_ms: duration_bucket(duration_ms),
    })
}

/// Strip query/fragment and credentials from a URL for logs.
pub fn redact_url(url: &str) -> String {
    let no_fragment = url.split('#').next().unwrap_or(url);
    let no_query = no_fragment.split('?').next().unwrap_or(no_fragment);
    if let Some(scheme_end) = no_query.find("://") {
        let rest = &no_query[scheme_end + 3..];
        if let Some(at) = rest.rfind('@') {
            return format!("{}://{}", &no_query[..scheme_end], &rest[at + 1..]);
        }
    }
    no_query.to_string()
}

/// Error taxonomy entry (D10): stable code, retryability, hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorInfo {
    pub code: &'static str,
    pub retryable: bool,
    pub hint: &'static str,
}

pub fn error_info(code: &str) -> ErrorInfo {
    match code {
        "WASM_LOAD_FAILED" => ErrorInfo {
            code: "WASM_LOAD_FAILED",
            retryable: true,
            hint: "check wasm URL and MIME type application/wasm",
        },
        "WEBGPU_UNAVAILABLE" => ErrorInfo {
            code: "WEBGPU_UNAVAILABLE",
            retryable: false,
            hint: "fall back to WebGL2 tier",
        },
        "ASSET_HASH_MISMATCH" => ErrorInfo {
            code: "ASSET_HASH_MISMATCH",
            retryable: false,
            hint: "republish manifest and assets together",
        },
        "EMBED_ORIGIN_DENIED" => ErrorInfo {
            code: "EMBED_ORIGIN_DENIED",
            retryable: false,
            hint: "add the embedding origin to the allowlist",
        },
        _ => ErrorInfo {
            code: "UNKNOWN",
            retryable: false,
            hint: "see player console for detail",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> EmbedPolicy {
        EmbedPolicy::new(vec!["https://host.example".into()], "nonce-123456".into()).unwrap()
    }
    fn msg(cmd: EmbedCommand) -> EmbedMessage {
        EmbedMessage {
            protocol_major: EMBED_PROTOCOL_MAJOR,
            protocol_minor: 0,
            nonce: "nonce-123456".into(),
            command: cmd,
        }
    }

    #[test]
    fn embed_origin_nonce_protocol_gates() {
        let p = policy();
        assert_eq!(
            p.validate("https://host.example", &msg(EmbedCommand::Pause)),
            EmbedVerdict::Accept
        );
        assert_eq!(
            p.validate("https://evil.example", &msg(EmbedCommand::Pause)),
            EmbedVerdict::Reject("EMBED_ORIGIN_DENIED")
        );
        let mut bad = msg(EmbedCommand::Pause);
        bad.nonce = "wrong-nonce".into();
        assert_eq!(
            p.validate("https://host.example", &bad),
            EmbedVerdict::Reject("EMBED_NONCE_MISMATCH")
        );
        let mut future = msg(EmbedCommand::Pause);
        future.protocol_major = 99;
        assert_eq!(
            p.validate("https://host.example", &future),
            EmbedVerdict::Reject("EMBED_PROTOCOL_MAJOR")
        );
    }

    #[test]
    fn embed_autoplay_and_volume_gates() {
        let mut p = policy();
        assert_eq!(
            p.validate("https://host.example", &msg(EmbedCommand::Play)),
            EmbedVerdict::Reject("EMBED_AUTOPLAY_DENIED")
        );
        p.allow_autoplay_command = true;
        assert_eq!(
            p.validate("https://host.example", &msg(EmbedCommand::Play)),
            EmbedVerdict::Accept
        );
        assert_eq!(
            p.validate("https://host.example", &msg(EmbedCommand::SetVolume(101))),
            EmbedVerdict::Reject("EMBED_VOLUME_RANGE")
        );
        assert!(EmbedPolicy::new(vec!["*".into()], "nonce-123456".into()).is_err());
        assert!(EmbedPolicy::new(vec!["https://a.example".into()], "short".into()).is_err());
    }

    #[test]
    fn sandbox_escape_refused() {
        assert!(sandbox_tokens(true, true, false, false).is_err());
        assert_eq!(
            sandbox_tokens(true, false, true, false).unwrap(),
            "allow-scripts allow-fullscreen"
        );
        assert_eq!(
            allow_attribute(true, false, true, false),
            "fullscreen; xr-spatial-tracking"
        );
    }

    #[test]
    fn csp_baseline_clean_and_audited() {
        let csp =
            CspPolicy::player_baseline("https://cdn.example", vec!["https://host.example".into()]);
        assert!(csp.audit().is_empty());
        let header = csp.header();
        assert!(header.contains("'wasm-unsafe-eval'"));
        assert!(!header.contains("'unsafe-eval';"));
        let mut weak = csp.clone();
        weak.script_src.push("'unsafe-inline'".into());
        assert_eq!(weak.audit(), vec!["CSP_UNSAFE_INLINE_SCRIPT"]);
    }

    #[test]
    fn trust_capabilities_shrink() {
        assert!(capabilities_for(TrustLevel::FirstParty).script_eval);
        assert!(!capabilities_for(TrustLevel::Untrusted).network_fetch);
        assert!(
            capabilities_for(TrustLevel::Untrusted).max_asset_bytes
                < capabilities_for(TrustLevel::Partner).max_asset_bytes
        );
    }

    #[test]
    fn migration_coverage_and_blockers() {
        let report = MigrationReport {
            items: MigrationReport::known_mappings(),
        };
        assert!(report.coverage() > 0.5 && report.coverage() < 1.0);
        assert_eq!(report.blockers().len(), 2);
        assert_eq!(MigrationReport { items: vec![] }.coverage(), 1.0);
    }

    #[test]
    fn deployment_cache_headers() {
        assert!(cache_control("app.abc123.js", true).contains("immutable"));
        assert_eq!(cache_control("index.html", false), "no-cache");
        assert!(cache_control("manifest.json", false).contains("max-age=300"));
        assert!(cache_control("core.wasm", false).contains("86400"));
    }

    #[test]
    fn telemetry_opt_in_allowlist_and_redaction() {
        assert!(telemetry_event("player_ready", "webgl2", "high", None, 42, false).is_none());
        assert!(telemetry_event("scene_name_leak", "webgl2", "high", None, 42, true).is_none());
        let e = telemetry_event(
            "player_error",
            "webgl2",
            "low",
            Some("WASM_LOAD_FAILED"),
            1234,
            true,
        )
        .unwrap();
        assert_eq!(e.duration_bucket_ms, 5_000);
        assert_eq!(
            redact_url("https://user:pass@cdn.example/a.wasm?token=x#y"),
            "https://cdn.example/a.wasm"
        );
        assert_eq!(error_info("WEBGPU_UNAVAILABLE").retryable, false);
        assert_eq!(error_info("nope").code, "UNKNOWN");
    }
}
