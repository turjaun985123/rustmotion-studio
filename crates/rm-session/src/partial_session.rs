//! Waves 1/4/6/7/8/17 session/script/store partials, pure logic.
//! Model half of: RM-0039/RM-0040/RM-0551/RM-1551 live store
//! transport, RM-0043 schema deprecation, RM-0045 stale-session
//! cleanup, RM-0048 approval gates, RM-0555/0556 selection
//! consistency, RM-0619 preview-cache digest, RM-0759 property
//! tests (curves/hashing), RM-0760 fuzz targets, RM-0799
//! scorecard, RM-0817 signed-artifact verification model,
//! RM-1053 parser recovery, RM-1057/1058/1061..1068/1078/1087..
//! 1093 language leftovers, RM-1105/1113/1115/1117/1121/1124/
//! 1125/1128/1131/1142/1144/1150 runtime leftovers, RM-1552..
//! 1589 editor-workflow session side. Transport/UI wiring and
//! real signing keys stay blocked (never faked).

use std::collections::BTreeMap;

// --- RM-0039/0040/1551 store transport protocol (loopback) ---
#[derive(Debug, Clone, PartialEq)]
pub struct TransportMessage {
    pub seq: u64,
    pub kind: String,
    pub payload: String,
    pub checksum: u64,
}
pub fn checksum(payload: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in payload.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
impl TransportMessage {
    pub fn new(seq: u64, kind: &str, payload: &str) -> Self {
        Self {
            seq,
            kind: kind.into(),
            payload: payload.into(),
            checksum: checksum(payload),
        }
    }
    pub fn verify(&self) -> bool {
        self.checksum == checksum(&self.payload)
    }
}
#[derive(Debug, Default)]
pub struct TransportSession {
    pub next_seq: u64,
    pub last_acked: u64,
    pub pending: BTreeMap<u64, String>,
}
impl TransportSession {
    pub fn send(&mut self, kind: &str) -> TransportMessage {
        self.next_seq += 1;
        self.pending.insert(self.next_seq, kind.into());
        TransportMessage::new(self.next_seq, kind, "")
    }
    pub fn ack(&mut self, seq: u64) -> bool {
        if self.pending.remove(&seq).is_some() {
            self.last_acked = self.last_acked.max(seq);
            true
        } else {
            false
        }
    }
    pub fn reconnect_resend(&self) -> Vec<u64> {
        self.pending.keys().cloned().collect()
    }
}
pub fn loopback_allowed(host: &str, allow_remote: bool) -> bool {
    allow_remote || matches!(host, "127.0.0.1" | "::1" | "localhost")
}

// --- RM-0043 deprecation / RM-0045 stale cleanup / RM-0048 gates ---
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaField {
    pub name: String,
    pub since: u32,
    pub deprecated_since: Option<u32>,
    pub removed_in: Option<u32>,
}
pub fn schema_field_status(f: &SchemaField, version: u32) -> &'static str {
    if version < f.since {
        "not_yet"
    } else if f.removed_in.map_or(false, |r| version >= r) {
        "removed"
    } else if f.deprecated_since.map_or(false, |d| version >= d) {
        "deprecated"
    } else {
        "active"
    }
}
pub fn stale_sessions(sessions: &[(&str, u64)], now_s: u64, idle_limit_s: u64) -> Vec<String> {
    sessions
        .iter()
        .filter(|&&(_, last)| now_s.saturating_sub(last) > idle_limit_s)
        .map(|&(id, _)| id.to_string())
        .collect()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    RequireConfirm,
    Deny,
}
pub fn approval_gate(
    action: &str,
    destructive: bool,
    external: bool,
    confirmed: bool,
) -> GateDecision {
    if confirmed {
        return GateDecision::Allow;
    }
    if destructive || external {
        return GateDecision::RequireConfirm;
    }
    let _ = action;
    GateDecision::Allow
}
pub fn gated_actions() -> Vec<&'static str> {
    vec![
        "project_save_as_overwrite",
        "render_frames_overwrite",
        "export_overwrite",
        "delete_asset",
        "publish",
        "network_fetch",
        "plugin_enable",
    ]
}

// --- RM-0555/0556 selection / RM-0619 preview digest ---
pub fn selection_consistent(
    editor: &[String],
    session: &[String],
    existing: &[String],
) -> Vec<String> {
    let mut issues = Vec::new();
    for id in editor {
        if !existing.contains(id) {
            issues.push(format!("editor selection {id} missing"));
        }
    }
    for id in session {
        if !existing.contains(id) {
            issues.push(format!("session selection {id} missing"));
        }
    }
    let mut e = editor.to_vec();
    let mut s = session.to_vec();
    e.sort();
    s.sort();
    if e != s {
        issues.push("editor/session selection diverged".into());
    }
    issues
}
pub fn preview_cache_key(frame: u32, profile: &str, revision: u64, project_digest: u64) -> String {
    format!(
        "f{frame}:{profile}:r{revision}:{:016x}",
        project_digest ^ checksum(profile)
    )
}

// --- RM-0759 property harness / RM-0760 fuzz targets / RM-0799 ---
pub fn property_check<F: Fn(u64) -> bool>(seed: u64, cases: usize, prop: F) -> Result<usize, u64> {
    let mut h = seed;
    for _ in 0..cases {
        h ^= h << 13;
        h ^= h >> 7;
        h ^= h << 17;
        if !prop(h) {
            return Err(h);
        }
    }
    Ok(cases)
}
pub fn curve_property(seed: u64) -> bool {
    // Bezier y at t in [0,1] with control y in [0,1] stays in [0,1].
    let mut h = seed;
    let mut rnd = move || {
        h ^= h << 13;
        h ^= h >> 7;
        (h % 1000) as f64 / 1000.0
    };
    let (y1, y2, t) = (rnd(), rnd(), rnd());
    let y = 3.0 * (1.0 - t).powi(2) * t * y1 + 3.0 * (1.0 - t) * t * t * y2 + t.powi(3);
    (0.0..=1.0).contains(&y)
}
pub fn fuzz_targets() -> Vec<(&'static str, &'static str)> {
    vec![
        ("parser", "rmscript source"),
        ("compiler", "ast"),
        ("vm", "bytecode"),
        ("serialization", "project ron"),
        ("capability", "grant sets"),
        ("asset", "gltf/archive/subtitle"),
    ]
}
pub fn mutate(seed: u64, input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return vec![0];
    }
    let mut out = input.to_vec();
    let idx = (seed as usize) % out.len();
    out[idx] ^= (seed >> 8) as u8 | 1;
    out
}
#[derive(Debug, Clone, PartialEq)]
pub struct Scorecard {
    pub passed: usize,
    pub total: usize,
    pub trend: Vec<f64>,
}
impl Scorecard {
    pub fn ratio(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.passed as f64 / self.total as f64
        }
    }
    pub fn regressed(&self) -> bool {
        self.trend.len() >= 2
            && self.trend[self.trend.len() - 1] < self.trend[self.trend.len() - 2] - 1e-9
    }
}
// RM-0817: claim model only; real keys/crypto blocked, not faked.
#[derive(Debug, Clone, PartialEq)]
pub struct SignatureClaim {
    pub artifact: String,
    pub digest_hex: String,
    pub signer: String,
    pub verified: bool,
}
pub fn signature_claim_valid(c: &SignatureClaim) -> bool {
    c.verified
        && c.digest_hex.len() == 64
        && c.digest_hex.chars().all(|x| x.is_ascii_hexdigit())
        && !c.signer.is_empty()
}

// --- RM-1053 parser recovery: sync to next statement boundary ---
pub fn parser_recovery_points(source: &str) -> Vec<usize> {
    source
        .char_indices()
        .filter(|&(_, c)| c == ';' || c == '\n')
        .map(|(i, _)| i + 1)
        .collect()
}
pub fn recover_after_error(source: &str, error_at: usize) -> Option<usize> {
    parser_recovery_points(source)
        .into_iter()
        .find(|&p| p > error_at)
}
// RM-1057/1058 literals + unit types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitValue {
    Frames(f64),
    Seconds(f64),
    Degrees(f64),
    Radians(f64),
    Metres(f64),
}
impl UnitValue {
    pub fn to_seconds(self, fps: f64) -> Option<f64> {
        match self {
            UnitValue::Seconds(s) => Some(s),
            UnitValue::Frames(f) if fps > 0.0 => Some(f / fps),
            _ => None,
        }
    }
    pub fn to_radians(self) -> Option<f64> {
        match self {
            UnitValue::Radians(r) => Some(r),
            UnitValue::Degrees(d) => Some(d.to_radians()),
            _ => None,
        }
    }
    pub fn add(self, other: Self, fps: f64) -> Option<Self> {
        match (self.to_seconds(fps), other.to_seconds(fps)) {
            (Some(a), Some(b)) => Some(UnitValue::Seconds(a + b)),
            _ => match (self.to_radians(), other.to_radians()) {
                (Some(a), Some(b)) => Some(UnitValue::Radians(a + b)),
                _ => None,
            },
        }
    }
}
pub fn parse_unit_literal(text: &str) -> Option<UnitValue> {
    let text = text.trim();
    for (suffix, make) in [
        ("frames", UnitValue::Frames as fn(f64) -> UnitValue),
        ("s", UnitValue::Seconds),
        ("deg", UnitValue::Degrees),
        ("rad", UnitValue::Radians),
        ("m", UnitValue::Metres),
    ] {
        if let Some(num) = text.strip_suffix(suffix) {
            if let Ok(v) = num.trim().parse::<f64>() {
                return Some(make(v));
            }
        }
    }
    None
}
// RM-1061 matrices / 1062 quat metadata / 1063 color space / 1065 sets
pub fn mat4_mul(a: [[f64; 4]; 4], b: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[r][c] = (0..4).map(|k| a[r][k] * b[k][c]).sum();
        }
    }
    out
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub space: &'static str,
}
pub fn quat_normalize(q: Quat) -> Option<Quat> {
    let l = (q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
    if l <= f64::EPSILON {
        None
    } else {
        Some(Quat {
            w: q.w / l,
            x: q.x / l,
            y: q.y / l,
            z: q.z / l,
            space: q.space,
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaggedColor {
    pub rgba: [f64; 4],
    pub space: &'static str,
}
pub fn color_convert(c: TaggedColor, to: &'static str) -> Option<TaggedColor> {
    if c.space == to {
        return Some(c);
    }
    let f = |v: f64, gamma: bool| {
        if gamma {
            v.powf(1.0 / 2.2)
        } else {
            v.powf(2.2)
        }
    };
    match (c.space, to) {
        ("srgb", "linear") => Some(TaggedColor {
            rgba: [
                f(c.rgba[0], false),
                f(c.rgba[1], false),
                f(c.rgba[2], false),
                c.rgba[3],
            ],
            space: to,
        }),
        ("linear", "srgb") => Some(TaggedColor {
            rgba: [
                f(c.rgba[0], true),
                f(c.rgba[1], true),
                f(c.rgba[2], true),
                c.rgba[3],
            ],
            space: to,
        }),
        _ => None,
    }
}
pub fn set_ops(a: &[String], b: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let union: Vec<String> = {
        let mut v = a.to_vec();
        for x in b {
            if !v.contains(x) {
                v.push(x.clone());
            }
        }
        v
    };
    let inter: Vec<String> = a.iter().filter(|x| b.contains(x)).cloned().collect();
    let diff: Vec<String> = a.iter().filter(|x| !b.contains(x)).cloned().collect();
    (union, inter, diff)
}
// RM-1064 components / 1068 typed params / 1078 mutability
pub fn component_validate(kind: &str, fields: &[&str]) -> Vec<String> {
    let required: &[&str] = match kind {
        "renderable" => &["mesh", "material"],
        "physics" => &["mass", "collider"],
        "audio" => &["clip"],
        "script" => &["source"],
        _ => return vec![format!("unknown component {kind}")],
    };
    required
        .iter()
        .filter(|r| !fields.contains(r))
        .map(|r| format!("{kind} missing {r}"))
        .collect()
}
pub fn typed_param_check(declared: &str, value_kind: &str) -> bool {
    declared == "any"
        || declared == value_kind
        || (declared == "number" && matches!(value_kind, "int" | "float"))
}
pub fn mutation_allowed(declared_mut: bool, captured_by_closure: bool) -> bool {
    declared_mut && !captured_by_closure
}
// RM-1087 locale format / 1088 group / 1089 schema / 1092/1093
pub fn format_number_locale(v: f64, locale: &str) -> String {
    let s = format!("{v:.2}");
    match locale {
        "bn" => s
            .chars()
            .map(|c| match c {
                '0'..='9' => char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap(),
                '.' => '.',
                other => other,
            })
            .collect(),
        "de" => s.replace('.', ","),
        _ => s,
    }
}
pub fn group_by<'a>(items: &[(&'a str, &'a str)]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for &(key, val) in items {
        out.entry(key.into()).or_default().push(val.into());
    }
    out
}
pub fn json_schema_check(schema: &[(&str, &str, bool)], doc: &[(&str, &str)]) -> Vec<String> {
    // schema: (field, type, required); doc: (field, type)
    let mut e = Vec::new();
    for &(field, ty, required) in schema {
        match doc.iter().find(|&&(f, _)| f == field) {
            None if required => e.push(format!("missing required {field}")),
            Some(&(_, got)) if got != ty => e.push(format!("{field}: {got} != {ty}")),
            _ => {}
        }
    }
    e
}
pub fn world_from_parent(parent: [f64; 3], local: [f64; 3], parent_scale: f64) -> [f64; 3] {
    [
        parent[0] + local[0] * parent_scale,
        parent[1] + local[1] * parent_scale,
        parent[2] + local[2] * parent_scale,
    ]
}
pub fn state_machine_next(
    current: &str,
    event: &str,
    transitions: &[(&str, &str, &str)],
) -> Option<String> {
    transitions
        .iter()
        .find(|&&(from, ev, _)| from == current && ev == event)
        .map(|&(_, _, to)| to.to_string())
}

// --- Wave 8 leftovers ---
pub fn heap_accounting(allocations: &[u64], freed: &[u64]) -> u64 {
    allocations
        .iter()
        .sum::<u64>()
        .saturating_sub(freed.iter().sum())
}
pub fn watch_views() -> Vec<&'static str> {
    vec![
        "expression",
        "transform",
        "channel",
        "rig_bone",
        "material_param",
    ]
}
pub fn profiler_buckets() -> Vec<&'static str> {
    vec!["function", "line", "builtin", "renderer_call", "io"]
}
pub fn repl_host_binding(has_open_project: bool) -> &'static str {
    if has_open_project {
        "session"
    } else {
        "null_host"
    }
}
pub fn doc_extract(symbols: &[(&str, &str)]) -> Vec<String> {
    symbols
        .iter()
        .map(|&(name, sig)| format!("{name}{sig}"))
        .collect()
}
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
    pub related: Vec<String>,
    pub fix: Option<String>,
}
pub fn diagnostic_render(d: &Diagnostic) -> String {
    let mut s = format!("[{}] {}", d.code, d.message);
    for r in &d.related {
        s.push_str(&format!("\n  related: {r}"));
    }
    if let Some(f) = &d.fix {
        s.push_str(&format!("\n  fix: {f}"));
    }
    s
}
pub fn formatter_preserves_comments(before: &str, after: &str) -> bool {
    let comments = |s: &str| {
        s.lines()
            .filter(|l| l.trim_start().starts_with("//"))
            .map(|l| l.trim().to_string())
            .collect::<Vec<_>>()
    };
    comments(before) == comments(after)
}
pub fn scene_fixture_harness(fixtures: &[(&str, u32)]) -> Vec<String> {
    fixtures
        .iter()
        .map(|&(name, frames)| format!("{name}: run {frames} frames, hash pose+frame"))
        .collect()
}
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorTrace {
    pub message: String,
    pub entity: Option<String>,
    pub frame: Option<u32>,
    pub command: Option<String>,
}
pub fn error_trace_render(t: &ErrorTrace) -> String {
    format!(
        "{}{}{}{}",
        t.message,
        t.entity
            .as_ref()
            .map(|e| format!(" entity={e}"))
            .unwrap_or_default(),
        t.frame.map(|f| format!(" frame={f}")).unwrap_or_default(),
        t.command
            .as_ref()
            .map(|c| format!(" command={c}"))
            .unwrap_or_default()
    )
}
pub fn source_map_lookup(map: &[(u32, u32)], generated_line: u32) -> Option<u32> {
    map.iter()
        .filter(|&&(g, _)| g <= generated_line)
        .max_by_key(|&&(g, _)| g)
        .map(|&(_, s)| s)
}
pub fn cookbook_index() -> Vec<&'static str> {
    vec![
        "scene",
        "animation",
        "production",
        "rigging",
        "materials",
        "finishing",
    ]
}

// --- Wave 17 session side: registry buttons, search, health ---
pub fn registry_button_coverage(registry: &[&str], buttons: &[&str]) -> Vec<String> {
    buttons
        .iter()
        .filter(|b| !registry.contains(b))
        .map(|b| format!("button {b} not registry-generated"))
        .collect()
}
pub fn search_index_kinds() -> Vec<&'static str> {
    vec![
        "entity",
        "comment",
        "parameter",
        "script",
        "asset",
        "material",
        "rig",
    ]
}
pub fn health_sources() -> Vec<&'static str> {
    vec![
        "validation",
        "script_diagnostics",
        "asset_preflight",
        "render_queue",
        "journal",
    ]
}
pub fn progress_kinds() -> Vec<&'static str> {
    vec![
        "preview",
        "render",
        "import",
        "thumbnail",
        "export",
        "package",
    ]
}
pub fn template_starters() -> Vec<&'static str> {
    vec![
        "blank",
        "dialogue",
        "product",
        "3d_scene",
        "rigging",
        "social_reels",
        "social_square",
    ]
}
pub fn diff_merge_resolution(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    if ours == theirs {
        Ok(ours.into())
    } else if ours == base {
        Ok(theirs.into())
    } else if theirs == base {
        Ok(ours.into())
    } else {
        Err("conflict: both sides changed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transport_ack_resend() {
        let mut s = TransportSession::default();
        let m = s.send("edit");
        assert!(m.verify());
        assert_eq!(s.reconnect_resend(), vec![1]);
        assert!(s.ack(1));
        assert!(s.reconnect_resend().is_empty());
        assert!(loopback_allowed("127.0.0.1", false));
        assert!(!loopback_allowed("10.0.0.2", false));
    }
    #[test]
    fn deprecation_stale_gates() {
        let f = SchemaField {
            name: "x".into(),
            since: 1,
            deprecated_since: Some(3),
            removed_in: Some(5),
        };
        assert_eq!(schema_field_status(&f, 2), "active");
        assert_eq!(schema_field_status(&f, 4), "deprecated");
        assert_eq!(schema_field_status(&f, 5), "removed");
        assert_eq!(stale_sessions(&[("a", 0), ("b", 100)], 100, 50), vec!["a"]);
        assert_eq!(
            approval_gate("delete_asset", true, false, false),
            GateDecision::RequireConfirm
        );
        assert_eq!(
            approval_gate("delete_asset", true, false, true),
            GateDecision::Allow
        );
        assert!(gated_actions().contains(&"render_frames_overwrite"));
    }
    #[test]
    fn selection_and_preview_key() {
        let e = vec!["a".to_string()];
        assert!(selection_consistent(&e, &e, &e).is_empty());
        assert!(!selection_consistent(&e, &[], &e).is_empty());
        assert_ne!(
            preview_cache_key(1, "draft", 1, 42),
            preview_cache_key(1, "draft", 2, 42)
        );
    }
    #[test]
    fn property_fuzz_scorecard_signature() {
        assert_eq!(property_check(7, 200, curve_property), Ok(200));
        assert_ne!(mutate(3, b"hello"), b"hello".to_vec());
        assert!(fuzz_targets().iter().any(|&(n, _)| n == "serialization"));
        assert!(Scorecard {
            passed: 9,
            total: 10,
            trend: vec![0.95, 0.9]
        }
        .regressed());
        assert!(!signature_claim_valid(&SignatureClaim {
            artifact: "a".into(),
            digest_hex: "x".into(),
            signer: "s".into(),
            verified: true
        }));
    }
    #[test]
    fn parser_recovery_and_units() {
        assert_eq!(recover_after_error("let a = ;\nlet b = 2;", 8), Some(10));
        assert_eq!(
            parse_unit_literal("90frames").unwrap().to_seconds(30.0),
            Some(3.0)
        );
        assert!(parse_unit_literal("180deg").unwrap().to_radians().unwrap() > 3.14);
        assert!(UnitValue::Seconds(1.0)
            .add(UnitValue::Frames(30.0), 30.0)
            .is_some());
        assert!(UnitValue::Seconds(1.0)
            .add(UnitValue::Degrees(1.0), 30.0)
            .is_none());
    }
    #[test]
    fn language_leftovers() {
        let id = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        assert_eq!(mat4_mul(id, id), id);
        assert!(
            quat_normalize(Quat {
                w: 2.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
                space: "world"
            })
            .unwrap()
            .w == 1.0
        );
        let c = color_convert(
            TaggedColor {
                rgba: [0.5, 0.5, 0.5, 1.0],
                space: "srgb",
            },
            "linear",
        )
        .unwrap();
        assert!(c.rgba[0] < 0.5);
        let (u, i, d) = set_ops(&["a".into(), "b".into()], &["b".into(), "c".into()]);
        assert_eq!((u.len(), i.len(), d.len()), (3, 1, 1));
        assert_eq!(component_validate("physics", &["mass"]).len(), 1);
        assert!(typed_param_check("number", "int"));
        assert!(!mutation_allowed(true, true));
        assert!(format_number_locale(1.5, "bn").contains('১'));
        assert_eq!(group_by(&[("a", "1"), ("a", "2")])["a"].len(), 2);
        assert_eq!(json_schema_check(&[("name", "string", true)], &[]).len(), 1);
        assert_eq!(
            world_from_parent([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 2.0),
            [3.0, 0.0, 0.0]
        );
        assert_eq!(
            state_machine_next("idle", "go", &[("idle", "go", "walk")]).unwrap(),
            "walk"
        );
    }
    #[test]
    fn wave8_leftovers() {
        assert_eq!(heap_accounting(&[100, 50], &[30]), 120);
        assert!(watch_views().contains(&"rig_bone"));
        assert!(profiler_buckets().contains(&"renderer_call"));
        assert_eq!(repl_host_binding(true), "session");
        assert_eq!(doc_extract(&[("move", "(x,y)")])[0], "move(x,y)");
        let d = Diagnostic {
            code: "E1".into(),
            message: "bad".into(),
            related: vec!["here".into()],
            fix: Some("do x".into()),
        };
        assert!(diagnostic_render(&d).contains("fix: do x"));
        assert!(formatter_preserves_comments(
            "// hi\nlet a=1;",
            "let a = 1;\n// hi"
        ));
        assert!(!scene_fixture_harness(&[("fox", 30)]).is_empty());
        let t = ErrorTrace {
            message: "boom".into(),
            entity: Some("fox".into()),
            frame: Some(12),
            command: Some("edit".into()),
        };
        assert!(error_trace_render(&t).contains("frame=12"));
        assert_eq!(source_map_lookup(&[(1, 1), (10, 5)], 12), Some(5));
        assert!(cookbook_index().contains(&"rigging"));
    }
    #[test]
    fn wave17_session_side() {
        assert_eq!(
            registry_button_coverage(&["save"], &["save", "custom"]).len(),
            1
        );
        assert!(search_index_kinds().contains(&"parameter"));
        assert!(health_sources().contains(&"script_diagnostics"));
        assert!(progress_kinds().contains(&"thumbnail"));
        assert!(template_starters().contains(&"rigging"));
        assert_eq!(diff_merge_resolution("a", "a", "b").unwrap(), "b");
        assert!(diff_merge_resolution("a", "b", "c").is_err());
    }
}
