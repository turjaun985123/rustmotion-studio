//! Subtitle cue model plus SRT / VTT / JSON interchange.
//!
//! Cues in a project are frame-based (dialogue lines + explicit
//! cues); interchange formats are timestamp-based. Conversion uses
//! the project fps, so a cue exported to SRT and re-imported lands
//! on the same frame (within timestamp millisecond rounding).
//! Word-level (karaoke) timings survive JSON; SRT/VTT have no
//! standard word timing, so they carry cue text only — stated, not
//! silently dropped without a note in docs/SUBTITLES.md.

use rm_core::Project;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum SubtitleError {
    #[error("invalid subtitle timestamp '{0}'")]
    Timestamp(String),
    #[error("invalid subtitle file: {0}")]
    Parse(String),
    #[error("invalid subtitle JSON: {0}")]
    Json(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordCue {
    pub text: String,
    pub start_seconds: f64,
    pub end_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub start_seconds: f64,
    pub end_seconds: f64,
    pub text: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub words: Vec<WordCue>,
}

fn default_language() -> String {
    "en".to_string()
}

impl Cue {
    pub fn is_active_at(&self, seconds: f64) -> bool {
        seconds >= self.start_seconds && seconds < self.end_seconds
    }
    /// Index of the word being spoken at `seconds`, if word timings
    /// exist and one covers the moment.
    pub fn active_word(&self, seconds: f64) -> Option<usize> {
        self.words
            .iter()
            .position(|w| seconds >= w.start_seconds && seconds < w.end_seconds)
    }
}

/// All subtitle cues of a project (dialogue lines first, then
/// explicit cues), sorted by start time.
pub fn cues_from_project(project: &Project) -> Vec<Cue> {
    let fps = project.fps.max(1) as f64;
    let mut cues: Vec<Cue> = Vec::new();
    // Multi-scene: offset each scene's cues by its global start.
    // (Materialized single-scene projects keep local timing, which
    // is what the compositor burn-in wants.)
    let scene_views: Vec<(u64, Project)> = if project.is_multi_scene() {
        let starts = project.scene_starts();
        (0..project.scenes.len())
            .map(|i| (starts[i], project.materialize_scene(i)))
            .collect()
    } else {
        vec![(0, project.clone())]
    };
    for (offset, scene_project) in &scene_views {
        for line in &scene_project.dialogue {
            cues.push(Cue {
                start_seconds: (line.start_frame + offset) as f64 / fps,
                end_seconds: (line.end_frame() + offset) as f64 / fps,
                text: line.subtitle().to_string(),
                language: line.language.clone(),
                words: line
                    .words
                    .iter()
                    .map(|w| WordCue {
                        text: w.text.clone(),
                        start_seconds: (w.start_frame + offset) as f64 / fps,
                        end_seconds: (w.end_frame + offset) as f64 / fps,
                    })
                    .collect(),
            });
        }
        for cue in &scene_project.subtitle_cues {
            cues.push(Cue {
                start_seconds: (cue.start_frame + offset) as f64 / fps,
                end_seconds: (cue.end_frame + offset) as f64 / fps,
                text: cue.text.clone(),
                language: cue.language.clone(),
                words: cue
                    .words
                    .iter()
                    .map(|w| WordCue {
                        text: w.text.clone(),
                        start_seconds: (w.start_frame + offset) as f64 / fps,
                        end_seconds: (w.end_frame + offset) as f64 / fps,
                    })
                    .collect(),
            });
        }
    }
    cues.sort_by(|a, b| {
        a.start_seconds
            .partial_cmp(&b.start_seconds)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    cues
}

fn format_timestamp(seconds: f64, separator: char) -> String {
    let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
    let ms = total_ms % 1000;
    let total_s = total_ms / 1000;
    format!(
        "{:02}:{:02}:{:02}{}{:03}",
        total_s / 3600,
        (total_s % 3600) / 60,
        total_s % 60,
        separator,
        ms
    )
}

fn parse_timestamp(text: &str) -> Result<f64, SubtitleError> {
    let text = text.trim();
    let (hms, ms) = text
        .split_once([',', '.'])
        .ok_or_else(|| SubtitleError::Timestamp(text.to_string()))?;
    let parts: Vec<&str> = hms.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [h, m, s] => (h.parse::<f64>(), m.parse::<f64>(), s.parse::<f64>()),
        [m, s] => (Ok(0.0), m.parse::<f64>(), s.parse::<f64>()),
        _ => return Err(SubtitleError::Timestamp(text.to_string())),
    };
    let ms: f64 = ms
        .parse()
        .map_err(|_| SubtitleError::Timestamp(text.to_string()))?;
    match (hours, minutes, seconds) {
        (Ok(h), Ok(m), Ok(s)) => Ok(h * 3600.0 + m * 60.0 + s + ms / 1000.0),
        _ => Err(SubtitleError::Timestamp(text.to_string())),
    }
}

/// Serialize cues as SubRip (SRT).
pub fn to_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (index, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            format_timestamp(cue.start_seconds, ','),
            format_timestamp(cue.end_seconds, ','),
            cue.text
        ));
    }
    out
}

/// Serialize cues as WebVTT.
pub fn to_vtt(cues: &[Cue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_timestamp(cue.start_seconds, '.'),
            format_timestamp(cue.end_seconds, '.'),
            cue.text
        ));
    }
    out
}

fn parse_timed_blocks(text: &str, vtt: bool) -> Result<Vec<Cue>, SubtitleError> {
    let mut cues = Vec::new();
    let normalized = text.replace("\r\n", "\n");
    for block in normalized.split("\n\n") {
        let block = block.trim();
        if block.is_empty() || (vtt && block.starts_with("WEBVTT")) {
            continue;
        }
        let mut lines = block.lines();
        let mut timing = None;
        let mut text_lines: Vec<&str> = Vec::new();
        for line in &mut lines {
            if line.contains("-->") {
                timing = Some(line.to_string());
                text_lines.extend(lines.by_ref());
                break;
            }
            // SRT index line / VTT cue identifier: skip until timing.
            continue;
        }
        let Some(timing) = timing else {
            return Err(SubtitleError::Parse(format!(
                "cue block without timing line: {block:?}"
            )));
        };
        let (start, rest) = timing
            .split_once("-->")
            .ok_or_else(|| SubtitleError::Parse(timing.clone()))?;
        let end_token = rest
            .split_whitespace()
            .next()
            .ok_or_else(|| SubtitleError::Parse(timing.clone()))?;
        cues.push(Cue {
            start_seconds: parse_timestamp(start)?,
            end_seconds: parse_timestamp(end_token)?,
            text: text_lines.join("\n").trim().to_string(),
            language: default_language(),
            words: Vec::new(),
        });
    }
    Ok(cues)
}

pub fn parse_srt(text: &str) -> Result<Vec<Cue>, SubtitleError> {
    parse_timed_blocks(text, false)
}

pub fn parse_vtt(text: &str) -> Result<Vec<Cue>, SubtitleError> {
    if !text.trim_start().starts_with("WEBVTT") {
        return Err(SubtitleError::Parse(
            "WebVTT file must start with WEBVTT".into(),
        ));
    }
    parse_timed_blocks(text, true)
}

/// Serialize cues as JSON (preserves language + word timings).
pub fn to_json(cues: &[Cue]) -> Result<String, SubtitleError> {
    serde_json::to_string_pretty(cues).map_err(|e| SubtitleError::Json(e.to_string()))
}

pub fn parse_json(text: &str) -> Result<Vec<Cue>, SubtitleError> {
    serde_json::from_str(text).map_err(|e| SubtitleError::Json(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cues() -> Vec<Cue> {
        vec![
            Cue {
                start_seconds: 1.0,
                end_seconds: 4.0,
                text: "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".into(),
                language: "bn".into(),
                words: vec![WordCue {
                    text: "স্কুলে".into(),
                    start_seconds: 2.0,
                    end_seconds: 3.0,
                }],
            },
            Cue {
                start_seconds: 5.5,
                end_seconds: 8.25,
                text: "The forest is beautiful today.".into(),
                language: "en".into(),
                words: Vec::new(),
            },
        ]
    }

    #[test]
    fn srt_roundtrip() {
        let cues = sample_cues();
        let text = to_srt(&cues);
        assert!(text.contains("00:00:01,000 --> 00:00:04,000"));
        assert!(text.contains("স্কুলে"));
        let parsed = parse_srt(&text).expect("parse srt");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].text, cues[0].text);
        assert_eq!(parsed[0].start_seconds, 1.0);
        assert_eq!(parsed[1].end_seconds, 8.25);
    }

    #[test]
    fn vtt_roundtrip_and_header_required() {
        let cues = sample_cues();
        let text = to_vtt(&cues);
        assert!(text.starts_with("WEBVTT"));
        assert!(text.contains("00:00:05.500 --> 00:00:08.250"));
        let parsed = parse_vtt(&text).expect("parse vtt");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[1].text, cues[1].text);
        assert!(parse_vtt("no header").is_err());
    }

    #[test]
    fn json_roundtrip_preserves_words_and_language() {
        let cues = sample_cues();
        let parsed = parse_json(&to_json(&cues).expect("json")).expect("parse json");
        assert_eq!(parsed, cues);
        assert_eq!(parsed[0].active_word(2.5), Some(0));
        assert_eq!(parsed[0].active_word(3.5), None);
        assert!(parsed[0].is_active_at(1.0));
        assert!(!parsed[0].is_active_at(4.0));
    }

    #[test]
    fn timestamp_parsing() {
        assert_eq!(parse_timestamp("01:02:03,500").unwrap(), 3723.5);
        assert_eq!(parse_timestamp("02:03.250").unwrap(), 123.25);
        assert!(parse_timestamp("soon").is_err());
        assert_eq!(format_timestamp(3723.5, ','), "01:02:03,500");
    }

    #[test]
    fn cues_from_project_dialogue_and_explicit() {
        let project = Project::from_ron(
            r#"(
                format_version: 3, name: "t", width: 640, height: 360,
                fps: 30, duration_frames: 360,
                dialogue: [(
                    text: "ক্ষমা করো", start_frame: 30, duration_frames: 60,
                    language: "bn",
                )],
                subtitle_cues: [(
                    start_frame: 120, end_frame: 180, text: "Hello",
                )],
            )"#,
        )
        .expect("project");
        let cues = cues_from_project(&project);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start_seconds, 1.0);
        assert_eq!(cues[0].end_seconds, 3.0);
        assert_eq!(cues[0].language, "bn");
        assert_eq!(cues[1].text, "Hello");
    }

    #[test]
    fn multi_scene_cues_offset_by_scene_start() {
        // Scene 1: 90 frames, dialogue at 30. 15-frame fade overlap,
        // so scene 2 starts at global 75; its dialogue at local 15
        // lands at global 90 (3.0s at 30fps).
        let project = Project::from_ron(
            r#"(
                format_version: 4, name: "t", width: 640, height: 360,
                fps: 30, duration_frames: 165,
                scenes: [
                    (id: "one", duration_frames: 90, dialogue: [(
                        text: "প্রথম", start_frame: 30, duration_frames: 30,
                        language: "bn",
                    )]),
                    (id: "two", duration_frames: 90, dialogue: [(
                        text: "দ্বিতীয়", start_frame: 15, duration_frames: 30,
                        language: "bn",
                    )]),
                ],
                sequence_transitions: [
                    (after_scene: 0, kind: Fade, duration_frames: 15),
                ],
            )"#,
        )
        .expect("v4 project");
        let cues = cues_from_project(&project);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start_seconds, 1.0);
        assert_eq!(cues[1].start_seconds, 3.0);
        assert_eq!(cues[1].end_seconds, 4.0);
    }
}
