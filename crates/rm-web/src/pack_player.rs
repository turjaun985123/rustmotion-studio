//! Mega pack (Plan 3 domain F): player state, JS/TS API model,
//! browser-editor model, accessibility, adapters, interaction,
//! A/V sync. Pure state machines with injected time; no DOM.
//! Covers F04 JS/TS API, F05 embed/player, F06 browser editor,
//! F11 web accessibility, F14 framework adapters, F15 real-time
//! interaction, F17 web audio/video sync model.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Idle,
    Loading,
    Ready,
    Playing,
    Paused,
    Seeking,
    Buffering,
    Ended,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerCommand {
    Load,
    Play,
    Pause,
    Seek,
    BufferStart,
    BufferEnd,
    Ended,
    Fail,
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: PlayerState,
    pub command: PlayerCommand,
    pub code: &'static str,
}

/// Player transport state machine (F05). `was_playing` is
/// remembered across seek/buffer so playback resumes correctly.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub state: PlayerState,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub loop_playback: bool,
    pub muted: bool,
    pub volume: f32,
    pub playback_rate: f32,
    was_playing: bool,
    pub captions_enabled: bool,
    pub caption_track: Option<String>,
    pub fullscreen: bool,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            state: PlayerState::Idle,
            position_ms: 0,
            duration_ms: 0,
            loop_playback: false,
            muted: false,
            volume: 1.0,
            playback_rate: 1.0,
            was_playing: false,
            captions_enabled: false,
            caption_track: None,
            fullscreen: false,
        }
    }
}

impl Player {
    pub fn apply(&mut self, cmd: PlayerCommand) -> Result<PlayerState, TransitionError> {
        use PlayerCommand as C;
        use PlayerState as S;
        let next = match (self.state, cmd) {
            (_, C::Reset) => S::Idle,
            (_, C::Fail) => S::Error,
            (S::Idle, C::Load) | (S::Ended, C::Load) | (S::Error, C::Load) => S::Loading,
            (S::Loading, C::Play) => S::Ready, // load finished signalled via Play->Ready gate below
            (S::Ready, C::Play) | (S::Paused, C::Play) => S::Playing,
            (S::Ended, C::Play) => {
                self.position_ms = 0;
                S::Playing
            }
            (S::Playing, C::Pause) => S::Paused,
            (S::Playing, C::Seek) | (S::Paused, C::Seek) | (S::Ready, C::Seek) => {
                self.was_playing = self.state == S::Playing;
                S::Seeking
            }
            (S::Seeking, C::BufferEnd) => {
                if self.was_playing {
                    S::Playing
                } else {
                    S::Paused
                }
            }
            (S::Playing, C::BufferStart) => {
                self.was_playing = true;
                S::Buffering
            }
            (S::Buffering, C::BufferEnd) => S::Playing,
            (S::Playing, C::Ended) => {
                if self.loop_playback {
                    self.position_ms = 0;
                    S::Playing
                } else {
                    self.position_ms = self.duration_ms;
                    S::Ended
                }
            }
            _ => {
                return Err(TransitionError {
                    from: self.state,
                    command: cmd,
                    code: "PLAYER_INVALID_TRANSITION",
                })
            }
        };
        self.state = next;
        Ok(next)
    }

    /// Mark loading complete (duration known).
    pub fn loaded(&mut self, duration_ms: u64) -> Result<(), TransitionError> {
        if self.state != PlayerState::Loading {
            return Err(TransitionError {
                from: self.state,
                command: PlayerCommand::Load,
                code: "PLAYER_NOT_LOADING",
            });
        }
        self.duration_ms = duration_ms;
        self.position_ms = 0;
        self.state = PlayerState::Ready;
        Ok(())
    }

    pub fn seek_to(&mut self, position_ms: u64) -> Result<(), TransitionError> {
        self.apply(PlayerCommand::Seek)?;
        self.position_ms = position_ms.min(self.duration_ms);
        self.apply(PlayerCommand::BufferEnd)?;
        Ok(())
    }

    /// Advance the playhead by wall-clock delta (playing only).
    pub fn tick(&mut self, delta_ms: u64) {
        if self.state != PlayerState::Playing {
            return;
        }
        let advance = (delta_ms as f32 * self.playback_rate) as u64;
        let next = self.position_ms + advance;
        if self.duration_ms > 0 && next >= self.duration_ms {
            let _ = self.apply(PlayerCommand::Ended);
        } else {
            self.position_ms = next;
        }
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 1.0);
        if self.volume > 0.0 {
            self.muted = false;
        }
    }
    pub fn effective_volume(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            self.volume
        }
    }
    pub fn set_rate(&mut self, rate: f32) -> Result<(), &'static str> {
        if !(0.25..=4.0).contains(&rate) {
            return Err("PLAYER_RATE_RANGE");
        }
        self.playback_rate = rate;
        Ok(())
    }
    pub fn fraction(&self) -> f32 {
        if self.duration_ms == 0 {
            0.0
        } else {
            self.position_ms as f32 / self.duration_ms as f32
        }
    }
}

/// Caption cue + active-cue lookup (F05/F17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptionCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub lang: String,
}

pub fn active_cue<'a>(cues: &'a [CaptionCue], position_ms: u64) -> Option<&'a CaptionCue> {
    cues.iter()
        .find(|c| position_ms >= c.start_ms && position_ms < c.end_ms)
}

pub fn validate_cues(cues: &[CaptionCue]) -> Vec<String> {
    let mut errors = Vec::new();
    let mut prev_end = 0u64;
    for (i, c) in cues.iter().enumerate() {
        if c.end_ms <= c.start_ms {
            errors.push(format!("cue {i}: end <= start"));
        }
        if i > 0 && c.start_ms < prev_end {
            errors.push(format!("cue {i}: overlaps previous"));
        }
        if c.text.trim().is_empty() {
            errors.push(format!("cue {i}: empty text"));
        }
        prev_end = c.end_ms;
    }
    errors
}

/// A/V sync assessment (F17): drift between audio clock and
/// video playhead; correction advice, never silent resync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAdvice {
    InSync,
    NudgeRate,
    HardResync,
}

pub fn av_sync(video_ms: i64, audio_ms: i64) -> (i64, SyncAdvice) {
    let drift = video_ms - audio_ms;
    let advice = if drift.abs() <= 40 {
        SyncAdvice::InSync
    } else if drift.abs() <= 250 {
        SyncAdvice::NudgeRate
    } else {
        SyncAdvice::HardResync
    };
    (drift, advice)
}

/// Keyboard control map (F11): every player action reachable
/// without a pointer; returns the action for a key name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAction {
    TogglePlay,
    SeekBack,
    SeekForward,
    VolumeUp,
    VolumeDown,
    ToggleMute,
    ToggleCaptions,
    ToggleFullscreen,
    FrameBack,
    FrameForward,
}

pub fn key_action(key: &str) -> Option<PlayerAction> {
    match key {
        " " | "k" => Some(PlayerAction::TogglePlay),
        "ArrowLeft" | "j" => Some(PlayerAction::SeekBack),
        "ArrowRight" | "l" => Some(PlayerAction::SeekForward),
        "ArrowUp" => Some(PlayerAction::VolumeUp),
        "ArrowDown" => Some(PlayerAction::VolumeDown),
        "m" => Some(PlayerAction::ToggleMute),
        "c" => Some(PlayerAction::ToggleCaptions),
        "f" => Some(PlayerAction::ToggleFullscreen),
        "," => Some(PlayerAction::FrameBack),
        "." => Some(PlayerAction::FrameForward),
        _ => None,
    }
}

/// ARIA snapshot the host renders (F11): labels are data so
/// they can be localized (Bangla/RTL included by caller).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AriaSnapshot {
    pub role: &'static str,
    pub label: String,
    pub value_now_percent: u32,
    pub pressed_play: bool,
    pub live_caption: Option<String>,
}

pub fn aria_snapshot(player: &Player, label: &str, live_caption: Option<String>) -> AriaSnapshot {
    AriaSnapshot {
        role: "application",
        label: label.to_string(),
        value_now_percent: (player.fraction() * 100.0).round() as u32,
        pressed_play: player.state == PlayerState::Playing,
        live_caption: if player.captions_enabled {
            live_caption
        } else {
            None
        },
    }
}

/// Contrast ratio check for overlay text (F11, WCAG formula).
pub fn contrast_ratio(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f32 {
    fn lum(c: (u8, u8, u8)) -> f32 {
        let f = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
    }
    let (a, b) = (lum(fg), lum(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn meets_wcag_aa(fg: (u8, u8, u8), bg: (u8, u8, u8), large_text: bool) -> bool {
    contrast_ratio(fg, bg) >= if large_text { 3.0 } else { 4.5 }
}

/// Reduced-motion / autoplay policy (F11/F12): autoplay only
/// muted+inline, and never when the user prefers reduced motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoplayPolicy {
    pub requested: bool,
    pub muted: bool,
    pub prefers_reduced_motion: bool,
    pub data_saver: bool,
}

pub fn autoplay_allowed(p: &AutoplayPolicy) -> bool {
    p.requested && p.muted && !p.prefers_reduced_motion && !p.data_saver
}

// ---- Browser editor model (F06) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneNode {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    pub visible: bool,
    pub locked: bool,
}

/// Minimal editor session: selection, visibility, undo stack of
/// inverse edits (D18). Rendering/inspector UI is the host's.
#[derive(Debug, Clone, Default)]
pub struct EditorSession {
    pub nodes: Vec<SceneNode>,
    pub selected: Option<String>,
    undo: Vec<EditorEdit>,
    redo: Vec<EditorEdit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EditorEdit {
    Rename {
        id: String,
        from: String,
        to: String,
    },
    SetVisible {
        id: String,
        from: bool,
        to: bool,
    },
}

impl EditorSession {
    pub fn node_mut(&mut self, id: &str) -> Option<&mut SceneNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }
    pub fn select(&mut self, id: &str) -> bool {
        if self.nodes.iter().any(|n| n.id == id) {
            self.selected = Some(id.to_string());
            true
        } else {
            false
        }
    }
    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), &'static str> {
        let node = self.node_mut(id).ok_or("EDITOR_NODE_MISSING")?;
        if node.locked {
            return Err("EDITOR_NODE_LOCKED");
        }
        let from = std::mem::replace(&mut node.name, name.to_string());
        self.undo.push(EditorEdit::Rename {
            id: id.into(),
            from,
            to: name.into(),
        });
        self.redo.clear();
        Ok(())
    }
    pub fn set_visible(&mut self, id: &str, visible: bool) -> Result<(), &'static str> {
        let node = self.node_mut(id).ok_or("EDITOR_NODE_MISSING")?;
        if node.locked {
            return Err("EDITOR_NODE_LOCKED");
        }
        let from = std::mem::replace(&mut node.visible, visible);
        self.undo.push(EditorEdit::SetVisible {
            id: id.into(),
            from,
            to: visible,
        });
        self.redo.clear();
        Ok(())
    }
    fn apply_edit(&mut self, edit: &EditorEdit, forward: bool) {
        match edit {
            EditorEdit::Rename { id, from, to } => {
                if let Some(n) = self.node_mut(id) {
                    n.name = if forward { to.clone() } else { from.clone() };
                }
            }
            EditorEdit::SetVisible { id, from, to } => {
                if let Some(n) = self.node_mut(id) {
                    n.visible = if forward { *to } else { *from };
                }
            }
        }
    }
    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(edit) => {
                self.apply_edit(&edit, false);
                self.redo.push(edit);
                true
            }
            None => false,
        }
    }
    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(edit) => {
                self.apply_edit(&edit, true);
                self.undo.push(edit);
                true
            }
            None => false,
        }
    }
    /// Children of `parent` (None = roots), in tree order.
    pub fn children<'a>(&'a self, parent: Option<&str>) -> Vec<&'a SceneNode> {
        self.nodes
            .iter()
            .filter(|n| n.parent.as_deref() == parent)
            .collect()
    }
}

// ---- Framework adapter lifecycle (F14) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterState {
    Unmounted,
    Mounting,
    Mounted,
    Unmounting,
    Disposed,
}

/// Lifecycle guard shared by React/Vue/Svelte wrappers: mount
/// once, dispose exactly once, no use-after-dispose (leak model).
#[derive(Debug, Clone)]
pub struct AdapterLifecycle {
    pub state: AdapterState,
    pub mount_count: u32,
    pub dispose_count: u32,
    pub listeners: u32,
}

impl Default for AdapterLifecycle {
    fn default() -> Self {
        AdapterLifecycle {
            state: AdapterState::Unmounted,
            mount_count: 0,
            dispose_count: 0,
            listeners: 0,
        }
    }
}

impl AdapterLifecycle {
    pub fn mount(&mut self) -> Result<(), &'static str> {
        match self.state {
            AdapterState::Unmounted => {
                self.state = AdapterState::Mounted;
                self.mount_count += 1;
                Ok(())
            }
            AdapterState::Disposed => Err("ADAPTER_DISPOSED"),
            _ => Err("ADAPTER_ALREADY_MOUNTED"),
        }
    }
    pub fn add_listener(&mut self) -> Result<(), &'static str> {
        if self.state != AdapterState::Mounted {
            return Err("ADAPTER_NOT_MOUNTED");
        }
        self.listeners += 1;
        Ok(())
    }
    /// Dispose removes every listener; second call is an error,
    /// so double-dispose bugs surface instead of leaking silently.
    pub fn dispose(&mut self) -> Result<u32, &'static str> {
        match self.state {
            AdapterState::Mounted | AdapterState::Unmounted => {
                let removed = self.listeners;
                self.listeners = 0;
                self.state = AdapterState::Disposed;
                self.dispose_count += 1;
                Ok(removed)
            }
            AdapterState::Disposed => Err("ADAPTER_DOUBLE_DISPOSE"),
            _ => Err("ADAPTER_BUSY"),
        }
    }
    pub fn leak_free(&self) -> bool {
        self.state != AdapterState::Disposed || self.listeners == 0
    }
}

// ---- Real-time interaction (F15) ----

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickRay {
    pub origin: [f32; 3],
    pub direction: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pickable {
    pub id: String,
    pub center: [f32; 3],
    pub radius: f32,
    pub visible: bool,
}

/// Nearest sphere hit along the ray (model picking; the real
/// renderer may refine with mesh tests). Returns (id, distance).
pub fn pick(ray: &PickRay, items: &[Pickable]) -> Option<(String, f32)> {
    let d = ray.direction;
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len == 0.0 {
        return None;
    }
    let dir = [d[0] / len, d[1] / len, d[2] / len];
    let mut best: Option<(String, f32)> = None;
    for item in items.iter().filter(|i| i.visible && i.radius > 0.0) {
        let oc = [
            item.center[0] - ray.origin[0],
            item.center[1] - ray.origin[1],
            item.center[2] - ray.origin[2],
        ];
        let tca = oc[0] * dir[0] + oc[1] * dir[1] + oc[2] * dir[2];
        if tca < 0.0 {
            continue;
        }
        let d2 = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - tca * tca;
        let r2 = item.radius * item.radius;
        if d2 > r2 {
            continue;
        }
        let t = tca - (r2 - d2).sqrt();
        if best.as_ref().map(|(_, bt)| t < *bt).unwrap_or(true) {
            best = Some((item.id.clone(), t));
        }
    }
    best
}

/// Pointer event coalescing: keep only the latest move per
/// frame, but never drop down/up (F15 input budget).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerKind {
    Down,
    Move,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerEvent {
    pub kind: PointerKind,
    pub x: f32,
    pub y: f32,
    pub at_ms: u64,
}

pub fn coalesce_pointer(events: &[PointerEvent]) -> Vec<PointerEvent> {
    let mut out: Vec<PointerEvent> = Vec::new();
    for e in events {
        if e.kind == PointerKind::Move {
            if let Some(last) = out.last_mut() {
                if last.kind == PointerKind::Move {
                    *last = *e;
                    continue;
                }
            }
        }
        out.push(*e);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_player() -> Player {
        let mut p = Player::default();
        p.apply(PlayerCommand::Load).unwrap();
        p.loaded(60_000).unwrap();
        p
    }

    #[test]
    fn player_lifecycle_and_loop() {
        let mut p = ready_player();
        assert_eq!(p.state, PlayerState::Ready);
        p.apply(PlayerCommand::Play).unwrap();
        p.tick(30_000);
        assert_eq!(p.position_ms, 30_000);
        p.tick(40_000);
        assert_eq!(p.state, PlayerState::Ended);
        p.apply(PlayerCommand::Play).unwrap(); // replay from 0
        assert_eq!(p.position_ms, 0);
        let mut q = ready_player();
        q.loop_playback = true;
        q.apply(PlayerCommand::Play).unwrap();
        q.tick(61_000);
        assert_eq!(q.state, PlayerState::Playing);
        assert_eq!(q.position_ms, 0);
    }

    #[test]
    fn player_invalid_transition_typed() {
        let mut p = Player::default();
        let e = p.apply(PlayerCommand::Play).unwrap_err();
        assert_eq!(e.code, "PLAYER_INVALID_TRANSITION");
        assert_eq!(p.state, PlayerState::Idle);
    }

    #[test]
    fn seek_preserves_playing_and_clamps() {
        let mut p = ready_player();
        p.apply(PlayerCommand::Play).unwrap();
        p.seek_to(999_999).unwrap();
        assert_eq!(p.position_ms, 60_000);
        assert_eq!(p.state, PlayerState::Playing);
        p.apply(PlayerCommand::Pause).unwrap();
        p.seek_to(5_000).unwrap();
        assert_eq!(p.state, PlayerState::Paused);
    }

    #[test]
    fn buffering_resumes() {
        let mut p = ready_player();
        p.apply(PlayerCommand::Play).unwrap();
        p.apply(PlayerCommand::BufferStart).unwrap();
        p.tick(10_000); // no advance while buffering
        assert_eq!(p.position_ms, 0);
        p.apply(PlayerCommand::BufferEnd).unwrap();
        assert_eq!(p.state, PlayerState::Playing);
    }

    #[test]
    fn volume_rate_captions_sync() {
        let mut p = ready_player();
        p.set_volume(2.0);
        assert_eq!(p.volume, 1.0);
        p.muted = true;
        assert_eq!(p.effective_volume(), 0.0);
        assert!(p.set_rate(10.0).is_err());
        assert!(p.set_rate(1.5).is_ok());
        let cues = vec![
            CaptionCue {
                start_ms: 0,
                end_ms: 1000,
                text: "হ্যালো".into(),
                lang: "bn".into(),
            },
            CaptionCue {
                start_ms: 1000,
                end_ms: 2000,
                text: "world".into(),
                lang: "en".into(),
            },
        ];
        assert!(validate_cues(&cues).is_empty());
        assert_eq!(active_cue(&cues, 1500).unwrap().text, "world");
        assert!(active_cue(&cues, 5000).is_none());
        assert_eq!(av_sync(1000, 1030).1, SyncAdvice::InSync);
        assert_eq!(av_sync(1000, 800).1, SyncAdvice::NudgeRate);
        assert_eq!(av_sync(2000, 1000).1, SyncAdvice::HardResync);
    }

    #[test]
    fn a11y_keys_contrast_autoplay() {
        assert_eq!(key_action(" "), Some(PlayerAction::TogglePlay));
        assert_eq!(key_action("x"), None);
        assert!(meets_wcag_aa((255, 255, 255), (0, 0, 0), false));
        assert!(!meets_wcag_aa((200, 200, 200), (210, 210, 210), false));
        let ok = AutoplayPolicy {
            requested: true,
            muted: true,
            prefers_reduced_motion: false,
            data_saver: false,
        };
        assert!(autoplay_allowed(&ok));
        assert!(!autoplay_allowed(&AutoplayPolicy { muted: false, ..ok }));
        assert!(!autoplay_allowed(&AutoplayPolicy {
            prefers_reduced_motion: true,
            ..ok
        }));
    }

    #[test]
    fn editor_undo_redo_and_locks() {
        let mut e = EditorSession::default();
        e.nodes.push(SceneNode {
            id: "a".into(),
            name: "Hero".into(),
            parent: None,
            visible: true,
            locked: false,
        });
        e.nodes.push(SceneNode {
            id: "b".into(),
            name: "Prop".into(),
            parent: Some("a".into()),
            visible: true,
            locked: true,
        });
        assert!(e.select("a"));
        assert!(!e.select("nope"));
        assert_eq!(e.children(None).len(), 1);
        assert_eq!(e.children(Some("a")).len(), 1);
        e.rename("a", "Champion").unwrap();
        assert!(e.rename("b", "X").is_err());
        assert!(e.undo());
        assert_eq!(e.nodes[0].name, "Hero");
        assert!(e.redo());
        assert_eq!(e.nodes[0].name, "Champion");
        e.set_visible("a", false).unwrap();
        assert!(e.undo());
        assert!(e.nodes[0].visible);
    }

    #[test]
    fn adapter_lifecycle_no_leak_no_double_dispose() {
        let mut a = AdapterLifecycle::default();
        assert!(a.add_listener().is_err());
        a.mount().unwrap();
        assert!(a.mount().is_err());
        a.add_listener().unwrap();
        a.add_listener().unwrap();
        assert_eq!(a.dispose().unwrap(), 2);
        assert!(a.leak_free());
        assert_eq!(a.dispose().unwrap_err(), "ADAPTER_DOUBLE_DISPOSE");
        assert!(a.mount().is_err());
    }

    #[test]
    fn picking_nearest_visible() {
        let ray = PickRay {
            origin: [0.0, 0.0, 0.0],
            direction: [0.0, 0.0, 1.0],
        };
        let items = vec![
            Pickable {
                id: "far".into(),
                center: [0.0, 0.0, 10.0],
                radius: 1.0,
                visible: true,
            },
            Pickable {
                id: "near".into(),
                center: [0.0, 0.0, 5.0],
                radius: 1.0,
                visible: true,
            },
            Pickable {
                id: "hidden".into(),
                center: [0.0, 0.0, 2.0],
                radius: 1.0,
                visible: false,
            },
            Pickable {
                id: "miss".into(),
                center: [5.0, 0.0, 5.0],
                radius: 1.0,
                visible: true,
            },
        ];
        let (id, dist) = pick(&ray, &items).unwrap();
        assert_eq!(id, "near");
        assert!((dist - 4.0).abs() < 0.001);
        assert!(pick(
            &PickRay {
                origin: [0.0; 3],
                direction: [0.0; 3]
            },
            &items
        )
        .is_none());
    }

    #[test]
    fn pointer_coalescing_keeps_down_up() {
        let ev = |kind, x| PointerEvent {
            kind,
            x,
            y: 0.0,
            at_ms: 0,
        };
        let events = vec![
            ev(PointerKind::Down, 0.0),
            ev(PointerKind::Move, 1.0),
            ev(PointerKind::Move, 2.0),
            ev(PointerKind::Move, 3.0),
            ev(PointerKind::Up, 3.0),
        ];
        let out = coalesce_pointer(&events);
        assert_eq!(out.len(), 3);
        assert_eq!(out[1].x, 3.0);
    }
}
