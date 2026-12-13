//! Phase C registration handlers: pack_player / pack_xr /
//! pack_quality exposed as JSON bridge commands (F05/F11/F16/
//! F18/F20). Pure decision logic only — no DOM, no device, no
//! transport; hosts probe and pass results in. Response shape
//! mirrors `runtime::handle`: `{ok:true, ...}` on success,
//! `{ok:false, error:{code, message}}` on a typed refusal.

use crate::pack_player::{
    active_cue, av_sync, contrast_ratio, key_action, meets_wcag_aa, CaptionCue, Player,
    PlayerAction, PlayerCommand, PlayerState, SyncAdvice,
};
use crate::pack_quality::{offline_missing, pwa_installable, pwa_missing, PwaCriteria};
use crate::pack_xr::{
    adapt_bitrate, decide_xr_session, stream_health, ReferenceSpace, StreamBudget, StreamHealth,
    XrCapabilities, XrSessionMode,
};
use serde_json::{json, Value};

pub(crate) fn err(code: &str, message: impl Into<String>) -> Value {
    json!({"ok": false, "error": {"code": code, "message": message.into()}})
}

pub(crate) fn get_bool(request: &Value, key: &str) -> bool {
    request.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub(crate) fn get_u64(request: &Value, key: &str) -> u64 {
    request.get(key).and_then(Value::as_u64).unwrap_or(0)
}

pub(crate) fn get_i64(request: &Value, key: &str) -> i64 {
    request.get(key).and_then(Value::as_i64).unwrap_or(0)
}

pub(crate) fn get_str<'a>(request: &'a Value, key: &str) -> &'a str {
    request.get(key).and_then(Value::as_str).unwrap_or("")
}

fn player_state(name: &str) -> Option<PlayerState> {
    Some(match name {
        "idle" => PlayerState::Idle,
        "loading" => PlayerState::Loading,
        "ready" => PlayerState::Ready,
        "playing" => PlayerState::Playing,
        "paused" => PlayerState::Paused,
        "seeking" => PlayerState::Seeking,
        "buffering" => PlayerState::Buffering,
        "ended" => PlayerState::Ended,
        "error" => PlayerState::Error,
        _ => return None,
    })
}

fn player_state_name(state: PlayerState) -> &'static str {
    match state {
        PlayerState::Idle => "idle",
        PlayerState::Loading => "loading",
        PlayerState::Ready => "ready",
        PlayerState::Playing => "playing",
        PlayerState::Paused => "paused",
        PlayerState::Seeking => "seeking",
        PlayerState::Buffering => "buffering",
        PlayerState::Ended => "ended",
        PlayerState::Error => "error",
    }
}

fn player_command(name: &str) -> Option<PlayerCommand> {
    Some(match name {
        "load" => PlayerCommand::Load,
        "play" => PlayerCommand::Play,
        "pause" => PlayerCommand::Pause,
        "seek" => PlayerCommand::Seek,
        "buffer_start" => PlayerCommand::BufferStart,
        "buffer_end" => PlayerCommand::BufferEnd,
        "ended" => PlayerCommand::Ended,
        "fail" => PlayerCommand::Fail,
        "reset" => PlayerCommand::Reset,
        _ => return None,
    })
}

fn action_name(action: PlayerAction) -> &'static str {
    match action {
        PlayerAction::TogglePlay => "toggle_play",
        PlayerAction::SeekBack => "seek_back",
        PlayerAction::SeekForward => "seek_forward",
        PlayerAction::VolumeUp => "volume_up",
        PlayerAction::VolumeDown => "volume_down",
        PlayerAction::ToggleMute => "toggle_mute",
        PlayerAction::ToggleCaptions => "toggle_captions",
        PlayerAction::ToggleFullscreen => "toggle_fullscreen",
        PlayerAction::FrameBack => "frame_back",
        PlayerAction::FrameForward => "frame_forward",
    }
}

fn rgb(request: &Value, key: &str) -> (u8, u8, u8) {
    let items = request.get(key).and_then(Value::as_array);
    let channel = |i: usize| {
        items
            .and_then(|a| a.get(i))
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(255) as u8
    };
    (channel(0), channel(1), channel(2))
}

/// Handle one player/xr/quality pack command. `None` = not ours.
pub fn handle_player_pack_command(request: &Value) -> Option<Value> {
    let cmd = get_str(request, "cmd");
    Some(match cmd {
        "pack_player_transition" => {
            let Some(state) = player_state(get_str(request, "state")) else {
                return Some(err(
                    "invalid_state",
                    format!("unknown player state '{}'", get_str(request, "state")),
                ));
            };
            let Some(command) = player_command(get_str(request, "command")) else {
                return Some(err(
                    "invalid_command",
                    format!("unknown player command '{}'", get_str(request, "command")),
                ));
            };
            let mut player = Player::default();
            player.state = state;
            player.position_ms = get_u64(request, "position_ms");
            player.duration_ms = get_u64(request, "duration_ms");
            match player.apply(command) {
                Ok(next) => json!({
                    "ok": true,
                    "state": player_state_name(next),
                    "position_ms": player.position_ms,
                }),
                Err(e) => err(
                    "invalid_transition",
                    format!(
                        "{}: cannot {} from {}",
                        e.code,
                        get_str(request, "command"),
                        player_state_name(e.from)
                    ),
                ),
            }
        }
        "pack_caption_at" => {
            let cues: Vec<CaptionCue> = request
                .get("cues")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|cue| CaptionCue {
                            start_ms: get_u64(cue, "start_ms"),
                            end_ms: get_u64(cue, "end_ms"),
                            text: get_str(cue, "text").to_string(),
                            lang: get_str(cue, "lang").to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            match active_cue(&cues, get_u64(request, "position_ms")) {
                Some(cue) => json!({
                    "ok": true,
                    "cue": {
                        "start_ms": cue.start_ms,
                        "end_ms": cue.end_ms,
                        "text": cue.text,
                        "lang": cue.lang,
                    }
                }),
                None => json!({"ok": true, "cue": Value::Null}),
            }
        }
        "pack_av_sync" => {
            let (drift_ms, advice) =
                av_sync(get_i64(request, "video_ms"), get_i64(request, "audio_ms"));
            json!({
                "ok": true,
                "drift_ms": drift_ms,
                "advice": match advice {
                    SyncAdvice::InSync => "in_sync",
                    SyncAdvice::NudgeRate => "nudge_rate",
                    SyncAdvice::HardResync => "hard_resync",
                },
            })
        }
        "pack_key_action" => json!({
            "ok": true,
            "action": key_action(get_str(request, "key")).map(action_name),
        }),
        "pack_contrast" => {
            let fg = rgb(request, "fg");
            let bg = rgb(request, "bg");
            json!({
                "ok": true,
                "ratio": contrast_ratio(fg, bg),
                "wcag_aa": meets_wcag_aa(fg, bg, false),
                "wcag_aa_large": meets_wcag_aa(fg, bg, true),
            })
        }
        "pack_xr_decide" => {
            let caps = XrCapabilities {
                webxr_present: get_bool(request, "webxr_present"),
                immersive_vr: get_bool(request, "immersive_vr"),
                immersive_ar: get_bool(request, "immersive_ar"),
                local_floor: get_bool(request, "local_floor"),
                bounded_floor: get_bool(request, "bounded_floor"),
                hand_tracking: get_bool(request, "hand_tracking"),
                layers: get_bool(request, "layers"),
            };
            let decision = decide_xr_session(&caps, get_bool(request, "prefer_ar"));
            json!({
                "ok": true,
                // Decision model only: no device claim (F16).
                "mode": decision.mode.map(|mode| match mode {
                    XrSessionMode::Inline => "inline",
                    XrSessionMode::ImmersiveVr => "immersive_vr",
                    XrSessionMode::ImmersiveAr => "immersive_ar",
                }),
                "reference_space": match decision.reference_space {
                    ReferenceSpace::Viewer => "viewer",
                    ReferenceSpace::Local => "local",
                    ReferenceSpace::LocalFloor => "local_floor",
                    ReferenceSpace::BoundedFloor => "bounded_floor",
                    ReferenceSpace::Unbounded => "unbounded",
                },
                "reasons": decision.reasons,
            })
        }
        "pack_stream_health" => {
            let budget = StreamBudget {
                target_latency_ms: get_u64(request, "target_latency_ms"),
                max_latency_ms: get_u64(request, "max_latency_ms"),
                bitrate_kbps: get_u64(request, "bitrate_kbps").min(u32::MAX as u64) as u32,
            };
            let health = stream_health(
                &budget,
                get_u64(request, "observed_latency_ms"),
                get_u64(request, "dropped_frames").min(u32::MAX as u64) as u32,
                get_u64(request, "total_frames").min(u32::MAX as u64) as u32,
            );
            json!({
                "ok": true,
                "health": match health {
                    StreamHealth::Healthy => "healthy",
                    StreamHealth::Degraded => "degraded",
                    StreamHealth::OverBudget => "over_budget",
                },
            })
        }
        "pack_adapt_bitrate" => {
            let health = match get_str(request, "health") {
                "healthy" => StreamHealth::Healthy,
                "degraded" => StreamHealth::Degraded,
                "over_budget" => StreamHealth::OverBudget,
                other => {
                    return Some(err(
                        "invalid_health",
                        format!("unknown stream health '{other}'"),
                    ))
                }
            };
            let clamp_u32 = |key: &str| get_u64(request, key).min(u32::MAX as u64) as u32;
            json!({
                "ok": true,
                "bitrate_kbps": adapt_bitrate(
                    clamp_u32("current_kbps"),
                    health,
                    clamp_u32("min_kbps"),
                    clamp_u32("max_kbps"),
                ),
            })
        }
        "pack_pwa_missing" => {
            let criteria = PwaCriteria {
                https: get_bool(request, "https"),
                has_manifest: get_bool(request, "has_manifest"),
                has_name: get_bool(request, "has_name"),
                has_start_url: get_bool(request, "has_start_url"),
                has_display_standalone: get_bool(request, "has_display_standalone"),
                has_icon_192: get_bool(request, "has_icon_192"),
                has_icon_512: get_bool(request, "has_icon_512"),
                has_service_worker: get_bool(request, "has_service_worker"),
            };
            json!({
                "ok": true,
                "installable": pwa_installable(&criteria),
                "missing": pwa_missing(&criteria),
            })
        }
        "pack_offline_missing" => {
            let strings = |key: &str| -> Vec<String> {
                request
                    .get(key)
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let required = strings("required");
            let cached = strings("cached");
            let required_refs: Vec<&str> = required.iter().map(|s| s.as_str()).collect();
            let cached_refs: Vec<&str> = cached.iter().map(|s| s.as_str()).collect();
            json!({
                "ok": true,
                "missing": offline_missing(&required_refs, &cached_refs),
            })
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(request: Value) -> Value {
        handle_player_pack_command(&request).expect("registered")
    }

    #[test]
    fn player_transition_round_trip() {
        let out =
            call(json!({"cmd": "pack_player_transition", "state": "ready", "command": "play"}));
        assert_eq!(out["ok"], json!(true));
        assert_eq!(out["state"], json!("playing"));
        let bad =
            call(json!({"cmd": "pack_player_transition", "state": "nope", "command": "play"}));
        assert_eq!(bad["ok"], json!(false));
        assert_eq!(bad["error"]["code"], json!("invalid_state"));
    }

    #[test]
    fn captions_and_sync() {
        let out = call(json!({
            "cmd": "pack_caption_at",
            "position_ms": 1500,
            "cues": [{"start_ms": 1000, "end_ms": 2000, "text": "হ্যালো", "lang": "bn"}]
        }));
        assert_eq!(out["cue"]["text"], json!("হ্যালো"));
        let none = call(json!({"cmd": "pack_caption_at", "position_ms": 5, "cues": []}));
        assert_eq!(none["cue"], Value::Null);
        let sync = call(json!({"cmd": "pack_av_sync", "video_ms": 1000, "audio_ms": 990}));
        assert_eq!(sync["advice"], json!("in_sync"));
    }

    #[test]
    fn accessibility_helpers() {
        assert_eq!(
            call(json!({"cmd": "pack_key_action", "key": "k"}))["action"],
            json!("toggle_play")
        );
        let contrast =
            call(json!({"cmd": "pack_contrast", "fg": [0, 0, 0], "bg": [255, 255, 255]}));
        assert_eq!(contrast["wcag_aa"], json!(true));
    }

    #[test]
    fn xr_and_stream_decisions() {
        let xr = call(json!({"cmd": "pack_xr_decide", "webxr_present": false}));
        assert_eq!(xr["ok"], json!(true));
        let health = call(json!({
            "cmd": "pack_stream_health",
            "target_latency_ms": 2000, "max_latency_ms": 5000, "bitrate_kbps": 2500,
            "observed_latency_ms": 9000, "dropped_frames": 0, "total_frames": 100
        }));
        assert_eq!(health["health"], json!("over_budget"));
        let bad = call(json!({"cmd": "pack_adapt_bitrate", "health": "great"}));
        assert_eq!(bad["ok"], json!(false));
    }

    #[test]
    fn pwa_and_offline() {
        let pwa = call(json!({"cmd": "pack_pwa_missing", "https": true}));
        assert_eq!(pwa["installable"], json!(false));
        assert!(pwa["missing"].as_array().expect("list").len() > 1);
        let offline = call(json!({
            "cmd": "pack_offline_missing",
            "required": ["a.wasm", "b.js"], "cached": ["a.wasm"]
        }));
        assert_eq!(offline["missing"], json!(["b.js"]));
        assert!(handle_player_pack_command(&json!({"cmd": "evaluate"})).is_none());
    }
}
