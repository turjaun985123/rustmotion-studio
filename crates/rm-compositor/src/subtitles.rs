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

// ---- Wave 20 finishing: ASS export + caption QA (RM-1713/1714/1720/1738) ----

/// ASS (Advanced SubStation Alpha) style for karaoke export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssStyle {
    pub font_name: String,
    pub font_size: u32,
    pub primary_color: String,
    pub highlight_color: String,
    pub outline_color: String,
    pub bold: bool,
    pub alignment: u32,
    pub margin_v: u32,
}

impl Default for AssStyle {
    fn default() -> AssStyle {
        AssStyle {
            font_name: "Noto Sans Bengali".into(),
            font_size: 48,
            primary_color: "&H00FFFFFF".into(),
            highlight_color: "&H0000FFFF".into(),
            outline_color: "&H00000000".into(),
            bold: true,
            alignment: 2,
            margin_v: 40,
        }
    }
}

fn ass_timestamp(seconds: f64) -> String {
    let total_cs = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}:{:02}.{:02}",
        total_cs / 360_000,
        (total_cs / 6_000) % 60,
        (total_cs / 100) % 60,
        total_cs % 100
    )
}

fn ass_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace('\n', "\\N")
}

/// Serialize cues as ASS with karaoke `\k` timing when word
/// timings exist (centiseconds per word), plain dialogue lines
/// otherwise. PlayRes matches the delivery frame size.
pub fn to_ass(cues: &[Cue], style: &AssStyle, width: u32, height: u32) -> String {
    let mut out = String::new();
    out.push_str("[Script Info]\nTitle: RustMotion subtitles\nScriptType: v4.00+\n");
    out.push_str(&format!(
        "PlayResX: {width}\nPlayResY: {height}\nWrapStyle: 0\n\n"
    ));
    out.push_str("[V4+ Styles]\n");
    out.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n");
    out.push_str(&format!(
        "Style: Default,{},{},{},{},{},&H64000000,{},0,0,0,100,100,0,0,1,2,0,{},{},{},{},1\n\n",
        style.font_name,
        style.font_size,
        style.primary_color,
        style.highlight_color,
        style.outline_color,
        if style.bold { -1 } else { 0 },
        style.alignment,
        40,
        40,
        style.margin_v,
    ));
    out.push_str("[Events]\n");
    out.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );
    for cue in cues {
        let text = if cue.words.is_empty() {
            ass_escape(&cue.text)
        } else {
            // Karaoke: \k<centiseconds> before each word; gaps
            // before the first word become a leading \k.
            let mut karaoke = String::new();
            let mut cursor = cue.start_seconds;
            for word in &cue.words {
                let gap_cs = ((word.start_seconds - cursor).max(0.0) * 100.0).round() as u64;
                if gap_cs > 0 {
                    karaoke.push_str(&format!("{{\\k{gap_cs}}}"));
                }
                let word_cs =
                    ((word.end_seconds - word.start_seconds).max(0.01) * 100.0).round() as u64;
                karaoke.push_str(&format!("{{\\k{word_cs}}}{}", ass_escape(&word.text)));
                cursor = word.end_seconds;
            }
            karaoke
        };
        out.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            ass_timestamp(cue.start_seconds),
            ass_timestamp(cue.end_seconds),
            text
        ));
    }
    out
}

/// Caption QA thresholds (RM-1720).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionQaOptions {
    pub max_chars_per_second: f64,
    pub max_line_chars: usize,
    pub max_lines: usize,
    pub min_duration_seconds: f64,
    pub max_duration_seconds: f64,
    /// Frame width the captions must fit (safe-area estimate).
    pub frame_width: u32,
    pub font_size_px: f64,
}

impl Default for CaptionQaOptions {
    fn default() -> CaptionQaOptions {
        CaptionQaOptions {
            max_chars_per_second: 20.0,
            max_line_chars: 42,
            max_lines: 2,
            min_duration_seconds: 0.8,
            max_duration_seconds: 7.0,
            frame_width: 1920,
            font_size_px: 48.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionIssue {
    pub cue_index: usize,
    pub kind: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionQaReport {
    pub cues: usize,
    pub issues: Vec<CaptionIssue>,
    pub max_cps: f64,
    pub languages: Vec<String>,
}

/// Grapheme-ish character count: combining marks (incl. Bengali
/// vowel signs and virama) do not count as separate characters,
/// so স্কুলে counts as its visible clusters, not codepoints.
pub fn visible_char_count(text: &str) -> usize {
    text.chars()
        .filter(|c| {
            !matches!(
                *c,
                '\u{0300}'..='\u{036F}'
                    | '\u{0981}'..='\u{0983}'
                    | '\u{09BC}'
                    | '\u{09BE}'..='\u{09C4}'
                    | '\u{09C7}'..='\u{09C8}'
                    | '\u{09CB}'..='\u{09CD}'
                    | '\u{09D7}'
                    | '\u{09E2}'..='\u{09E3}'
                    | '\u{200C}'..='\u{200D}'
            )
        })
        .count()
}

/// Caption QA: overlaps, reading speed (CPS), line length/count,
/// duration bounds, safe-area width estimate. Missing-glyph
/// checks live in the compositor (font stack); see
/// `Compositor::caption_glyph_issues`.
pub fn caption_qa(cues: &[Cue], options: &CaptionQaOptions) -> CaptionQaReport {
    let mut issues = Vec::new();
    let mut max_cps = 0.0f64;
    let mut languages: Vec<String> = Vec::new();
    // Safe area: 90% of frame width; average glyph ~0.55em.
    let safe_chars = if options.font_size_px > 0.0 {
        ((options.frame_width as f64 * 0.9) / (options.font_size_px * 0.55)).floor() as usize
    } else {
        usize::MAX
    };
    for (index, cue) in cues.iter().enumerate() {
        if !languages.contains(&cue.language) {
            languages.push(cue.language.clone());
        }
        let duration = cue.end_seconds - cue.start_seconds;
        let mut issue = |kind: &str, message: String| {
            issues.push(CaptionIssue {
                cue_index: index,
                kind: kind.to_string(),
                message,
            });
        };
        if duration <= 0.0 {
            issue(
                "duration",
                format!("cue {index} ends at or before it starts ({duration:.2}s)"),
            );
            continue;
        }
        if duration < options.min_duration_seconds {
            issue(
                "duration",
                format!(
                    "cue {index} shows for {duration:.2}s (< {:.2}s minimum)",
                    options.min_duration_seconds
                ),
            );
        }
        if duration > options.max_duration_seconds {
            issue(
                "duration",
                format!(
                    "cue {index} shows for {duration:.2}s (> {:.2}s maximum)",
                    options.max_duration_seconds
                ),
            );
        }
        let chars = visible_char_count(&cue.text.replace('\n', " "));
        let cps = chars as f64 / duration;
        max_cps = max_cps.max(cps);
        if cps > options.max_chars_per_second {
            issue(
                "reading-speed",
                format!(
                    "cue {index} reads at {cps:.1} chars/s (> {:.1})",
                    options.max_chars_per_second
                ),
            );
        }
        let lines: Vec<&str> = cue.text.lines().collect();
        if lines.len() > options.max_lines {
            issue(
                "lines",
                format!(
                    "cue {index} has {} lines (> {})",
                    lines.len(),
                    options.max_lines
                ),
            );
        }
        for line in &lines {
            let line_chars = visible_char_count(line);
            if line_chars > options.max_line_chars {
                issue(
                    "line-length",
                    format!(
                        "cue {index} line has {line_chars} chars (> {})",
                        options.max_line_chars
                    ),
                );
            }
            if line_chars > safe_chars {
                issue(
                    "safe-area",
                    format!(
                        "cue {index} line ({line_chars} chars) may exceed the 90% safe area at {}px font on {}px frame",
                        options.font_size_px, options.frame_width
                    ),
                );
            }
        }
        if cue.text.trim().is_empty() {
            issue("empty", format!("cue {index} has no text"));
        }
        if let Some(next) = cues.get(index + 1) {
            if next.start_seconds < cue.end_seconds {
                issue(
                    "overlap",
                    format!(
                        "cue {index} overlaps cue {} by {:.2}s",
                        index + 1,
                        cue.end_seconds - next.start_seconds
                    ),
                );
            }
        }
        // Word timings must sit inside the cue.
        for word in &cue.words {
            if word.start_seconds < cue.start_seconds - 0.001
                || word.end_seconds > cue.end_seconds + 0.001
            {
                issue(
                    "word-timing",
                    format!("cue {index} word '{}' timing escapes the cue", word.text),
                );
            }
        }
    }
    CaptionQaReport {
        cues: cues.len(),
        issues,
        max_cps,
        languages,
    }
}

/// Group cues by language for multi-track export, preserving
/// order; languages sorted for determinism.
pub fn cues_by_language(cues: &[Cue]) -> Vec<(String, Vec<Cue>)> {
    let mut languages: Vec<String> = Vec::new();
    for cue in cues {
        if !languages.contains(&cue.language) {
            languages.push(cue.language.clone());
        }
    }
    languages.sort();
    languages
        .into_iter()
        .map(|language| {
            let group = cues
                .iter()
                .filter(|cue| cue.language == language)
                .cloned()
                .collect();
            (language, group)
        })
        .collect()
}

#[cfg(test)]
mod finishing_tests {
    use super::*;

    #[test]
    fn ass_karaoke_and_style() {
        let cues = vec![Cue {
            start_seconds: 1.0,
            end_seconds: 4.0,
            text: "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".into(),
            language: "bn".into(),
            words: vec![WordCue {
                text: "স্কুলে".into(),
                start_seconds: 2.0,
                end_seconds: 3.0,
            }],
        }];
        let ass = to_ass(&cues, &AssStyle::default(), 1920, 1080);
        assert!(ass.contains("PlayResX: 1920"));
        assert!(ass.contains("Noto Sans Bengali"));
        assert!(ass.contains("\\k"), "{ass}");
        assert!(ass.contains("স্কুলে"));
        assert!(ass.contains("Dialogue: 0,0:00:01.00,0:00:04.00"));
    }

    #[test]
    fn caption_qa_flags_problems() {
        let cues = vec![
            Cue {
                start_seconds: 0.0,
                end_seconds: 0.5,
                text: "This cue is far too fast to read comfortably at all".into(),
                language: "en".into(),
                words: Vec::new(),
            },
            Cue {
                start_seconds: 0.4,
                end_seconds: 3.0,
                text: "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".into(),
                language: "bn".into(),
                words: Vec::new(),
            },
        ];
        let report = caption_qa(&cues, &CaptionQaOptions::default());
        let kinds: Vec<&str> = report.issues.iter().map(|i| i.kind.as_str()).collect();
        assert!(kinds.contains(&"reading-speed"), "{kinds:?}");
        assert!(kinds.contains(&"overlap"), "{kinds:?}");
        assert!(kinds.contains(&"duration"), "{kinds:?}");
        assert_eq!(report.languages, vec!["en".to_string(), "bn".to_string()]);
        // Conjuncts count as clusters, not codepoints.
        assert!(visible_char_count("স্কুলে") < "স্কুলে".chars().count());
        assert_eq!(visible_char_count("hello"), 5);
        let grouped = cues_by_language(&cues);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].0, "bn");
    }
}
