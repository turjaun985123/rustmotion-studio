//! Write-only domain C governance: D14 security, D16
//! observability, D17 accessibility/localization, D18 undo and
//! recovery, D19 collaboration/diff, D28 templates, D36 opt-in
//! telemetry, D37 cost, D38 approvals, D39 backup, D40
//! concurrency, D41 plugins, D43 asset pipeline, D44 privacy,
//! D46 deprecation, D47 release gate, D48 acceptance demo and
//! D50 ownership/runbook for C01..C20.
//!
//! D50 honesty: `owner_person` is `None` for every workstream.
//! The runbook/escalation machinery is real and tested, but the
//! cell stays blocked-human until a person is named and the
//! runbook is drilled; `write_c_owner_countable` says so in code.

use std::collections::BTreeMap;

use crate::write_c_catalog::{WriteCWs, WRITE_C_WS};
use crate::write_c_surfaces::{write_c_apply, write_c_commands, WriteCSession};

// ---- D14 security and capability ------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WriteCRole {
    Viewer,
    Editor,
    Publisher,
    Admin,
}

/// Role -> capabilities. Viewer is read-only; destructive render
/// commands additionally need Publisher (see D38 approvals).
pub fn write_c_capabilities(role: WriteCRole) -> Vec<&'static str> {
    match role {
        WriteCRole::Viewer => vec!["render:read"],
        WriteCRole::Editor => vec!["render:read", "render:author", "render:tune"],
        WriteCRole::Publisher => {
            vec![
                "render:read",
                "render:author",
                "render:tune",
                "render:publish",
            ]
        }
        WriteCRole::Admin => vec!["render:admin"],
    }
}

pub fn write_c_role_can(role: WriteCRole, ws: &WriteCWs, command: &str) -> bool {
    let spec = match write_c_commands(ws).into_iter().find(|c| c.name == command) {
        Some(s) => s,
        None => return false,
    };
    if spec.destructive && role < WriteCRole::Publisher {
        return false;
    }
    let caps = write_c_capabilities(role);
    caps.contains(&spec.capability) || caps.contains(&"render:admin")
}

// ---- D16 observability ----------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCMetric {
    pub name: String,
    pub kind: &'static str, // counter | gauge | histogram
    pub unit: &'static str,
}

pub fn write_c_metrics(ws: &WriteCWs) -> Vec<WriteCMetric> {
    let slug = ws.slug.replace('-', "_");
    vec![
        WriteCMetric {
            name: format!("render_{slug}_commands_total"),
            kind: "counter",
            unit: "commands",
        },
        WriteCMetric {
            name: format!("render_{slug}_entities"),
            kind: "gauge",
            unit: ws.unit,
        },
        WriteCMetric {
            name: format!("render_{slug}_frame_ms"),
            kind: "histogram",
            unit: "ms",
        },
        WriteCMetric {
            name: format!("render_{slug}_errors_total"),
            kind: "counter",
            unit: "errors",
        },
    ]
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WriteCStatus {
    pub commands: BTreeMap<String, u64>,
    pub errors: BTreeMap<String, u64>,
    pub last_frame_ms: BTreeMap<String, f64>,
}

impl WriteCStatus {
    pub fn record(&mut self, ws_code: &str, ok: bool, frame_ms: f64) {
        *self.commands.entry(ws_code.to_string()).or_insert(0) += 1;
        if !ok {
            *self.errors.entry(ws_code.to_string()).or_insert(0) += 1;
        }
        if frame_ms.is_finite() && frame_ms >= 0.0 {
            self.last_frame_ms.insert(ws_code.to_string(), frame_ms);
        }
    }
    /// Agent-readable one-line status; contains no scene content.
    pub fn summary(&self, ws_code: &str) -> String {
        format!(
            "{ws_code} commands={} errors={} last_frame_ms={:.3}",
            self.commands.get(ws_code).copied().unwrap_or(0),
            self.errors.get(ws_code).copied().unwrap_or(0),
            self.last_frame_ms.get(ws_code).copied().unwrap_or(0.0)
        )
    }
    pub fn over_budget(&self, ws: &WriteCWs) -> bool {
        self.last_frame_ms.get(ws.code).copied().unwrap_or(0.0) > ws.budget_ms
    }
}

// ---- D17 accessibility and localization -----------------------

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCA11y {
    pub ws: &'static str,
    pub label_en: &'static str,
    pub label_bn: &'static str,
    pub aria_role: &'static str,
    pub focus_order: usize,
}

/// WCAG relative-luminance contrast ratio for sRGB triples.
pub fn write_c_contrast_ratio(fg: [u8; 3], bg: [u8; 3]) -> f64 {
    fn lum(c: [u8; 3]) -> f64 {
        let f = |v: u8| {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    }
    let (a, b) = (lum(fg), lum(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn write_c_a11y(ws: &WriteCWs, index: usize) -> WriteCA11y {
    WriteCA11y {
        ws: ws.code,
        label_en: ws.name,
        label_bn: ws.name_bn,
        aria_role: match ws.code {
            "C11" | "C01" => "tree",
            "C19" | "C20" => "status",
            "C18" => "textbox",
            _ => "region",
        },
        focus_order: index + 1,
    }
}

/// Text direction for a label: Bangla/English are LTR; the check
/// exists so RTL locales (Arabic/Hebrew ranges) flip correctly.
pub fn write_c_text_dir(text: &str) -> &'static str {
    for c in text.chars() {
        match c {
            '\u{0590}'..='\u{08FF}' => return "rtl",
            c if c.is_alphabetic() => return "ltr",
            _ => {}
        }
    }
    "ltr"
}

// ---- D18 undo and recovery ------------------------------------

fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Append-only journal of applied commands; serializes with a
/// checksum so crash recovery can detect a torn write.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCJournal {
    pub entries: Vec<String>,
    pub cursor: usize,
}

impl WriteCJournal {
    pub fn push(&mut self, entry: String) {
        self.entries.truncate(self.cursor);
        self.entries.push(entry);
        self.cursor = self.entries.len();
    }
    pub fn undo(&mut self) -> Option<&str> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        self.entries.get(self.cursor).map(String::as_str)
    }
    pub fn redo(&mut self) -> Option<&str> {
        let entry = self.entries.get(self.cursor)?;
        self.cursor += 1;
        Some(entry.as_str())
    }
    pub fn serialize(&self) -> String {
        let body = self.entries.join("\n");
        format!(
            "write-c-journal v1 cursor={} fnv={:016x}\n{body}",
            self.cursor,
            fnv(&body)
        )
    }
    pub fn restore(text: &str) -> Result<Self, String> {
        let (head, body) = text.split_once('\n').ok_or("missing journal header")?;
        let mut cursor = None;
        let mut check = None;
        for part in head.split_whitespace().skip(2) {
            if let Some(v) = part.strip_prefix("cursor=") {
                cursor = v.parse::<usize>().ok();
            }
            if let Some(v) = part.strip_prefix("fnv=") {
                check = u64::from_str_radix(v, 16).ok();
            }
        }
        if check != Some(fnv(body)) {
            return Err("journal checksum mismatch (torn write)".to_string());
        }
        let entries: Vec<String> = if body.is_empty() {
            Vec::new()
        } else {
            body.lines().map(str::to_string).collect()
        };
        let cursor = cursor.ok_or("missing cursor")?.min(entries.len());
        Ok(Self { entries, cursor })
    }
}

// ---- D19 collaboration and diff -------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<(String, f64, f64)>,
}

pub fn write_c_diff(before: &BTreeMap<String, f64>, after: &BTreeMap<String, f64>) -> WriteCDiff {
    let mut d = WriteCDiff {
        added: Vec::new(),
        removed: Vec::new(),
        changed: Vec::new(),
    };
    for (k, v) in after {
        match before.get(k) {
            None => d.added.push(k.clone()),
            Some(old) if (old - v).abs() > f64::EPSILON => d.changed.push((k.clone(), *old, *v)),
            _ => {}
        }
    }
    for k in before.keys() {
        if !after.contains_key(k) {
            d.removed.push(k.clone());
        }
    }
    d
}

/// Three-way merge: disjoint edits merge, same-key divergent
/// edits are conflicts (never silently last-writer-wins).
pub fn write_c_merge3(
    base: &BTreeMap<String, f64>,
    ours: &BTreeMap<String, f64>,
    theirs: &BTreeMap<String, f64>,
) -> (BTreeMap<String, f64>, Vec<String>) {
    let mut merged = base.clone();
    let mut conflicts = Vec::new();
    let mut keys: Vec<&String> = ours.keys().chain(theirs.keys()).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let (b, o, t) = (base.get(k), ours.get(k), theirs.get(k));
        let pick = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(k.clone());
            b
        };
        match pick {
            Some(v) => {
                merged.insert(k.clone(), *v);
            }
            None => {
                merged.remove(k);
            }
        }
    }
    (merged, conflicts)
}

// ---- D28 templates and presets --------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCPreset {
    pub ws: &'static str,
    pub name: &'static str,
    pub params: Vec<(&'static str, f64)>,
}

pub fn write_c_presets(ws: &WriteCWs) -> Vec<WriteCPreset> {
    vec![
        WriteCPreset {
            ws: ws.code,
            name: ws.preset,
            params: vec![("amount", ws.budget_ms), ("enabled", 1.0)],
        },
        WriteCPreset {
            ws: ws.code,
            name: "minimal",
            params: vec![("amount", ws.budget_ms / 4.0), ("enabled", 1.0)],
        },
    ]
}

/// Instantiate a preset through the real command path, so a
/// preset can never smuggle an out-of-range value past D09.
pub fn write_c_apply_preset(
    session: &mut WriteCSession,
    ws: &WriteCWs,
    preset_name: &str,
) -> Result<String, String> {
    let preset = write_c_presets(ws)
        .into_iter()
        .find(|p| p.name == preset_name)
        .ok_or_else(|| format!("unknown preset {preset_name} for {}", ws.code))?;
    let amount = preset
        .params
        .iter()
        .find(|(k, _)| *k == "amount")
        .map(|(_, v)| *v);
    let applied = write_c_apply(
        session,
        ws.code,
        ws.commands[0],
        preset.name,
        amount,
        Some(true),
        &["render:author"],
    )
    .map_err(|e| e.to_string())?;
    Ok(applied.event)
}

// ---- D36 opt-in telemetry -------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCTelemetry {
    pub opted_in: bool,
    pub queue: Vec<String>,
    pub capacity: usize,
    pub dropped: u64,
}

impl WriteCTelemetry {
    pub fn new(capacity: usize) -> Self {
        Self {
            opted_in: false,
            queue: Vec::new(),
            capacity,
            dropped: 0,
        }
    }
    /// Only allowlisted feature/health events, only after opt-in.
    /// Scene/user content keys are rejected, not redacted-after.
    pub fn record(&mut self, event: &str, fields: &[(&str, &str)]) -> bool {
        const ALLOWED: &[&str] = &[
            "feature_used",
            "render_finished",
            "error_code",
            "tier_selected",
        ];
        const FORBIDDEN: &[&str] = &["scene", "project", "path", "user", "text", "title"];
        if !self.opted_in || !ALLOWED.contains(&event) {
            return false;
        }
        if fields.iter().any(|(k, _)| FORBIDDEN.contains(k)) {
            return false;
        }
        if self.queue.len() >= self.capacity {
            self.dropped += 1;
            return false;
        }
        let rendered: Vec<String> = fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
        self.queue.push(format!("{event} {}", rendered.join(" ")));
        true
    }
    pub fn flush(&mut self) -> Vec<String> {
        std::mem::take(&mut self.queue)
    }
}

// ---- D37 cost controls + D38 approval gates -------------------

#[derive(Debug, Clone, PartialEq)]
pub struct WriteCCost {
    pub ws: &'static str,
    pub units: f64,
    pub unit: &'static str,
    pub estimate_ms: f64,
    pub over_cap: bool,
    pub needs_approval: bool,
}

/// Cost estimate from the workstream budget: units are charged
/// at budget-per-1000-units; approval is required above the cap.
pub fn write_c_estimate_cost(ws: &WriteCWs, units: f64, cap_ms: f64) -> WriteCCost {
    let units = if units.is_finite() && units > 0.0 {
        units
    } else {
        0.0
    };
    let estimate_ms = units / 1000.0 * ws.budget_ms;
    WriteCCost {
        ws: ws.code,
        units,
        unit: ws.unit,
        estimate_ms,
        over_cap: estimate_ms > cap_ms,
        needs_approval: estimate_ms > cap_ms / 2.0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCActionKind {
    Author,
    Destructive,
    Expensive,
    External,
    Publish,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCApproval {
    pub kind: WriteCActionKind,
    pub approvers: Vec<String>,
    pub required: usize,
}

impl WriteCApproval {
    pub fn new(kind: WriteCActionKind) -> Self {
        let required = match kind {
            WriteCActionKind::Author => 0,
            WriteCActionKind::Destructive | WriteCActionKind::Expensive => 1,
            WriteCActionKind::External | WriteCActionKind::Publish => 2,
        };
        Self {
            kind,
            approvers: Vec::new(),
            required,
        }
    }
    /// Distinct approvers only; the requester cannot self-approve
    /// a gated action.
    pub fn approve(&mut self, requester: &str, approver: &str) -> bool {
        if approver.is_empty()
            || approver == requester
            || self.approvers.iter().any(|a| a == approver)
        {
            return false;
        }
        self.approvers.push(approver.to_string());
        true
    }
    pub fn granted(&self) -> bool {
        self.approvers.len() >= self.required
    }
}

// ---- D39 backup and recovery ----------------------------------

pub fn write_c_snapshot(session: &WriteCSession) -> String {
    let mut body = String::new();
    for (k, v) in &session.amounts {
        let en = session.enabled.get(k).copied().unwrap_or(true);
        body.push_str(&format!("{k} {v} {en}\n"));
    }
    format!(
        "write-c-snapshot v1 rev={} fnv={:016x}\n{body}",
        session.revision,
        fnv(&body)
    )
}

pub fn write_c_restore_snapshot(text: &str) -> Result<WriteCSession, String> {
    let (head, body) = text.split_once('\n').ok_or("missing snapshot header")?;
    let mut check = None;
    let mut revision = 0u64;
    for part in head.split_whitespace().skip(2) {
        if let Some(v) = part.strip_prefix("fnv=") {
            check = u64::from_str_radix(v, 16).ok();
        }
        if let Some(v) = part.strip_prefix("rev=") {
            revision = v.parse().unwrap_or(0);
        }
    }
    if check != Some(fnv(body)) {
        return Err("snapshot checksum mismatch (corrupt backup)".to_string());
    }
    let mut session = WriteCSession {
        revision,
        ..Default::default()
    };
    for line in body.lines() {
        let mut p = line.split_whitespace();
        if let (Some(k), Some(a), Some(e)) = (p.next(), p.next(), p.next()) {
            let amount: f64 = a.parse().map_err(|_| "bad snapshot amount".to_string())?;
            session.amounts.insert(k.to_string(), amount);
            session.enabled.insert(k.to_string(), e == "true");
        }
    }
    Ok(session)
}

// ---- D40 concurrency ------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCLeases {
    /// key -> (holder, version, lamport clock)
    pub held: BTreeMap<String, (String, u64, u64)>,
    pub clock: u64,
}

impl WriteCLeases {
    /// Acquire or renew; a live lease held by someone else blocks.
    pub fn acquire(
        &mut self,
        key: &str,
        holder: &str,
        expected_version: u64,
    ) -> Result<u64, String> {
        if let Some((h, v, _)) = self.held.get(key) {
            if h != holder {
                return Err(format!("{key} leased by {h}"));
            }
            if *v != expected_version {
                return Err(format!("stale version for {key}: have {v}"));
            }
        }
        self.clock += 1;
        let version = expected_version + 1;
        self.held
            .insert(key.to_string(), (holder.to_string(), version, self.clock));
        Ok(version)
    }
    pub fn release(&mut self, key: &str, holder: &str) -> bool {
        match self.held.get(key) {
            Some((h, _, _)) if h == holder => {
                self.held.remove(key);
                true
            }
            _ => false,
        }
    }
}

// ---- D41 plugins ----------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCPluginHook {
    pub name: String,
    pub ws: &'static str,
    pub capability: &'static str,
    pub api_major: u32,
}

/// Capability-scoped hook registry: a plugin may only hook a
/// workstream with a capability it was granted, on the current
/// API major, and never with a destructive capability.
pub fn write_c_register_hook(
    hooks: &mut Vec<WriteCPluginHook>,
    hook: WriteCPluginHook,
    granted: &[&str],
) -> Result<(), String> {
    if hook.api_major != crate::write_c_surfaces::WRITE_C_API_VERSION.major {
        return Err("plugin API major mismatch".to_string());
    }
    if !granted.contains(&hook.capability) {
        return Err(format!(
            "capability {} not granted to plugin",
            hook.capability
        ));
    }
    if hook.capability == "render:publish" || hook.capability == "render:admin" {
        return Err("plugins cannot hold publish/admin capability".to_string());
    }
    if hooks.iter().any(|h| h.name == hook.name) {
        return Err(format!("duplicate hook {}", hook.name));
    }
    hooks.push(hook);
    Ok(())
}

// ---- D43 asset pipeline + D44 privacy -------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCAsset {
    pub id: String,
    pub ws: &'static str,
    pub content_hash: u64,
    pub license: String,
    pub derivatives: Vec<String>,
}

pub fn write_c_asset_ok(asset: &WriteCAsset) -> Result<(), String> {
    const KNOWN: &[&str] = &["CC0", "CC-BY", "MIT", "Apache-2.0", "proprietary-owned"];
    if asset.content_hash == 0 {
        return Err("asset has no content hash".to_string());
    }
    if !KNOWN.contains(&asset.license.as_str()) {
        return Err(format!("unknown license {} fails closed", asset.license));
    }
    Ok(())
}

/// Relink by content hash: a moved asset keeps identity.
pub fn write_c_relink<'a>(assets: &'a [WriteCAsset], hash: u64) -> Option<&'a WriteCAsset> {
    assets.iter().find(|a| a.content_hash == hash)
}

/// D44 minimization: proof records keep hash + length only.
pub fn write_c_minimize(text: &str) -> (u64, usize) {
    (fnv(text), text.len())
}

/// Redact known secret shapes from a log line.
pub fn write_c_redact(line: &str) -> String {
    line.split_whitespace()
        .map(|tok| {
            let lower = tok.to_ascii_lowercase();
            if lower.contains("token=")
                || lower.contains("password=")
                || lower.contains("secret=")
                || tok.starts_with("gho_")
                || tok.starts_with("sk-")
            {
                "[redacted]"
            } else {
                tok
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCRetention {
    pub keep_days: u32,
    pub delete_on_request: bool,
}

pub fn write_c_retention_expired(policy: &WriteCRetention, age_days: u32) -> bool {
    age_days > policy.keep_days
}

// ---- D46 deprecation + D47 release gate -----------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCDeprecation {
    Active,
    Deprecated { since_day: u32, remove_day: u32 },
    Removed,
}

pub fn write_c_deprecation_warning(state: WriteCDeprecation, today: u32) -> Option<String> {
    match state {
        WriteCDeprecation::Active => None,
        WriteCDeprecation::Deprecated { since_day, remove_day } => Some(format!(
            "deprecated since day {since_day}, removal day {remove_day} ({} days left); migrate now",
            remove_day.saturating_sub(today)
        )),
        WriteCDeprecation::Removed => Some("removed; use the replacement API".to_string()),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteCReleaseGate {
    pub tests_green: bool,
    pub security_reviewed: bool,
    pub docs_updated: bool,
    pub migration_fixture: bool,
    pub rollback_plan: bool,
}

impl WriteCReleaseGate {
    pub fn blockers(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.tests_green {
            out.push("tests not green");
        }
        if !self.security_reviewed {
            out.push("security not reviewed");
        }
        if !self.docs_updated {
            out.push("docs not updated");
        }
        if !self.migration_fixture {
            out.push("no migration fixture");
        }
        if !self.rollback_plan {
            out.push("no rollback plan");
        }
        out
    }
    pub fn releasable(&self) -> bool {
        self.blockers().is_empty()
    }
}

// ---- D48 acceptance demo --------------------------------------

/// Executable acceptance scenario per workstream: apply the
/// preset, tune it, verify state, undo. Returns step log; the
/// demo passes only if every step's assertion holds.
pub fn write_c_acceptance_demo(ws: &WriteCWs) -> Result<Vec<String>, String> {
    let mut session = WriteCSession::default();
    let mut log = Vec::new();
    log.push(write_c_apply_preset(&mut session, ws, ws.preset)?);
    let key = format!("{}/{}", ws.code, ws.preset);
    let before = session
        .amounts
        .get(&key)
        .copied()
        .ok_or("preset did not land")?;
    let applied = write_c_apply(
        &mut session,
        ws.code,
        ws.commands[1],
        ws.preset,
        Some(before * 2.0),
        Some(true),
        &["render:tune"],
    )
    .map_err(|e| e.to_string())?;
    log.push(applied.event.clone());
    let after = session.amounts.get(&key).copied().unwrap_or(0.0);
    if (after - before * 2.0).abs() > 1e-9 {
        return Err(format!("{} demo tune did not apply", ws.code));
    }
    crate::write_c_surfaces::write_c_undo(&mut session, &applied);
    let restored = session.amounts.get(&key).copied().unwrap_or(0.0);
    if (restored - before).abs() > 1e-9 {
        return Err(format!("{} demo undo did not restore", ws.code));
    }
    log.push(format!(
        "{} demo ok: {} preset verified in {}",
        ws.code, ws.preset, ws.unit
    ));
    Ok(log)
}

// ---- D50 ownership and runbook (blocked-human) ----------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteCOwner {
    pub ws: &'static str,
    pub role: &'static str,
    /// `None` until a human names a person. Never invent one.
    pub owner_person: Option<String>,
    pub runbook: Vec<String>,
    pub escalation: &'static str,
}

pub fn write_c_owner(ws: &WriteCWs) -> WriteCOwner {
    WriteCOwner {
        ws: ws.code,
        role: "render-workstream-owner",
        owner_person: None,
        runbook: vec![
            format!("reproduce with the {} acceptance demo", ws.code),
            format!("check {} status summary and error counter", ws.code),
            format!("roll back via snapshot restore; verify {} budget", ws.code),
            "escalate with the redacted status line, never scene content".to_string(),
        ],
        escalation: "render lead -> studio owner",
    }
}

/// D50 counts only with a named person and a drilled runbook.
pub fn write_c_owner_countable(owner: &WriteCOwner, drilled: bool) -> bool {
    owner
        .owner_person
        .as_deref()
        .is_some_and(|p| !p.trim().is_empty())
        && drilled
        && owner.runbook.len() >= 3
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_c_catalog::write_c_ws;

    #[test]
    fn roles_gate_authoring_and_destructive() {
        let c19 = write_c_ws("C19").unwrap();
        assert!(!write_c_role_can(WriteCRole::Viewer, c19, "set_budget"));
        assert!(write_c_role_can(WriteCRole::Editor, c19, "set_budget"));
        assert!(!write_c_role_can(WriteCRole::Editor, c19, "trim_memory"));
        assert!(write_c_role_can(WriteCRole::Publisher, c19, "trim_memory"));
        assert!(write_c_role_can(WriteCRole::Admin, c19, "trim_memory"));
        assert!(!write_c_role_can(WriteCRole::Admin, c19, "nope"));
    }

    #[test]
    fn metrics_and_status_are_content_free() {
        for ws in &WRITE_C_WS {
            assert_eq!(write_c_metrics(ws).len(), 4);
        }
        let mut st = WriteCStatus::default();
        st.record("C07", true, 2.0);
        st.record("C07", false, 9.0);
        assert_eq!(
            st.summary("C07"),
            "C07 commands=2 errors=1 last_frame_ms=9.000"
        );
        assert!(st.over_budget(write_c_ws("C07").unwrap()));
    }

    #[test]
    fn a11y_labels_contrast_and_direction() {
        for (i, ws) in WRITE_C_WS.iter().enumerate() {
            let a = write_c_a11y(ws, i);
            assert!(!a.label_bn.is_empty() && a.focus_order == i + 1);
            assert_eq!(write_c_text_dir(a.label_bn), "ltr");
        }
        assert_eq!(write_c_text_dir("مرحبا"), "rtl");
        assert!(write_c_contrast_ratio([0, 0, 0], [255, 255, 255]) > 20.0);
        assert!(write_c_contrast_ratio([128, 128, 128], [128, 128, 128]) < 1.01);
    }

    #[test]
    fn journal_undo_redo_and_torn_write_detection() {
        let mut j = WriteCJournal::default();
        j.push("C01.add_node a".into());
        j.push("C01.reparent_node a".into());
        assert_eq!(j.undo(), Some("C01.reparent_node a"));
        assert_eq!(j.redo(), Some("C01.reparent_node a"));
        let text = j.serialize();
        assert_eq!(WriteCJournal::restore(&text).unwrap(), j);
        let torn = text.replace("reparent", "reparenX");
        assert!(WriteCJournal::restore(&torn).is_err());
    }

    #[test]
    fn diff_and_merge3_conflicts_never_silent() {
        let base: BTreeMap<String, f64> =
            [("a".into(), 1.0), ("b".into(), 2.0)].into_iter().collect();
        let mut ours = base.clone();
        ours.insert("a".into(), 10.0);
        let mut theirs = base.clone();
        theirs.insert("b".into(), 20.0);
        let (merged, conflicts) = write_c_merge3(&base, &ours, &theirs);
        assert!(conflicts.is_empty());
        assert_eq!(merged.get("a"), Some(&10.0));
        assert_eq!(merged.get("b"), Some(&20.0));
        theirs.insert("a".into(), 99.0);
        let (_, conflicts) = write_c_merge3(&base, &ours, &theirs);
        assert_eq!(conflicts, vec!["a".to_string()]);
        let d = write_c_diff(&base, &ours);
        assert_eq!(d.changed.len(), 1);
    }

    #[test]
    fn presets_demos_and_snapshot_round_trip_all_ws() {
        for ws in &WRITE_C_WS {
            let log = write_c_acceptance_demo(ws).unwrap();
            assert_eq!(log.len(), 3, "{}", ws.code);
            let mut s = WriteCSession::default();
            write_c_apply_preset(&mut s, ws, "minimal").unwrap();
            let restored = write_c_restore_snapshot(&write_c_snapshot(&s)).unwrap();
            assert_eq!(restored.amounts, s.amounts);
        }
        assert!(
            write_c_restore_snapshot("write-c-snapshot v1 rev=1 fnv=0000000000000000\nx").is_err()
        );
    }

    #[test]
    fn telemetry_opt_in_allowlist_and_bounds() {
        let mut t = WriteCTelemetry::new(2);
        assert!(!t.record("feature_used", &[("ws", "C07")]));
        t.opted_in = true;
        assert!(t.record("feature_used", &[("ws", "C07")]));
        assert!(!t.record("feature_used", &[("scene", "secret")]));
        assert!(!t.record("scene_uploaded", &[("ws", "C07")]));
        assert!(t.record("error_code", &[("code", "E1")]));
        assert!(!t.record("error_code", &[("code", "E2")]));
        assert_eq!(t.dropped, 1);
        assert_eq!(t.flush().len(), 2);
    }

    #[test]
    fn cost_approval_lease_plugin_asset_privacy() {
        let c16 = write_c_ws("C16").unwrap();
        let cost = write_c_estimate_cost(c16, 100_000.0, 100.0);
        assert!(cost.over_cap && cost.needs_approval);
        let mut ap = WriteCApproval::new(WriteCActionKind::Publish);
        assert!(!ap.approve("req", "req"));
        assert!(ap.approve("req", "a"));
        assert!(!ap.granted());
        assert!(ap.approve("req", "b"));
        assert!(ap.granted());

        let mut leases = WriteCLeases::default();
        assert_eq!(leases.acquire("C01/main", "alice", 0).unwrap(), 1);
        assert!(leases.acquire("C01/main", "bob", 1).is_err());
        assert!(leases.acquire("C01/main", "alice", 0).is_err()); // stale
        assert!(leases.release("C01/main", "alice"));

        let mut hooks = Vec::new();
        let hook = WriteCPluginHook {
            name: "h1".into(),
            ws: "C04",
            capability: "render:tune",
            api_major: 1,
        };
        assert!(write_c_register_hook(&mut hooks, hook.clone(), &["render:tune"]).is_ok());
        assert!(write_c_register_hook(&mut hooks, hook, &["render:tune"]).is_err());

        let asset = WriteCAsset {
            id: "tex-1".into(),
            ws: "C05",
            content_hash: 42,
            license: "CC0".into(),
            derivatives: vec!["mip-chain".into()],
        };
        assert!(write_c_asset_ok(&asset).is_ok());
        assert_eq!(
            write_c_relink(&[asset], 42).map(|a| a.id.as_str()),
            Some("tex-1")
        );
        assert_eq!(
            write_c_redact("token=abc ok gho_xyz"),
            "[redacted] ok [redacted]"
        );
        assert!(write_c_retention_expired(
            &WriteCRetention {
                keep_days: 30,
                delete_on_request: true
            },
            31
        ));
    }

    #[test]
    fn deprecation_release_gate_and_owner_blocked() {
        assert!(write_c_deprecation_warning(WriteCDeprecation::Active, 10).is_none());
        let w = write_c_deprecation_warning(
            WriteCDeprecation::Deprecated {
                since_day: 1,
                remove_day: 90,
            },
            10,
        )
        .unwrap();
        assert!(w.contains("80 days left"));
        let mut gate = WriteCReleaseGate::default();
        assert_eq!(gate.blockers().len(), 5);
        gate.tests_green = true;
        gate.security_reviewed = true;
        gate.docs_updated = true;
        gate.migration_fixture = true;
        gate.rollback_plan = true;
        assert!(gate.releasable());
        for ws in &WRITE_C_WS {
            let owner = write_c_owner(ws);
            assert!(owner.owner_person.is_none());
            assert!(!write_c_owner_countable(&owner, true));
        }
    }
}
