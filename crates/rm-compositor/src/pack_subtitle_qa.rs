//! Plan 3 domain G16 (subtitle half) — subtitle/caption QA and
//! placement models (RM-8751..8800).
//!
//! Pure logic complementing `subtitles.rs` (parsing/formatting and
//! its caption QA): reading-speed bands by audience, grapheme-ish
//! visible counting that does not punish Bangla conjuncts, safe
//! areas, contrast, forced/default track rules, karaoke timing,
//! and script detection for font-coverage planning. No shaping or
//! rasterization here. Not wired into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- cues

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub speaker: Option<String>,
}

impl QaCue {
    pub fn duration_ms(&self) -> u64 {
        self.end_ms.saturating_sub(self.start_ms)
    }
}

/// Visible character count approximation: Unicode scalar count
/// excluding combining marks (general category Mn/Me approximated
/// by the common combining ranges) and zero-width joiners, so a
/// Bangla conjunct like স্কুলে is not counted as if every code
/// point were a separate glyph. Honest limit: not full grapheme
/// segmentation; Phase B may swap in a segmenter.
pub fn visible_chars(text: &str) -> usize {
    text.chars()
        .filter(|c| !is_combining(*c) && *c != '\u{200d}' && *c != '\u{200c}')
        .count()
}

fn is_combining(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036f}'   // combining diacriticals
        | '\u{0981}'..='\u{0983}' // Bengali signs
        | '\u{09bc}'
        | '\u{09be}'..='\u{09c4}' // Bengali vowel signs
        | '\u{09c7}'..='\u{09c8}'
        | '\u{09cb}'..='\u{09cd}' // incl. virama
        | '\u{09d7}'
        | '\u{09e2}'..='\u{09e3}'
        | '\u{064b}'..='\u{065f}' // Arabic vowel marks
        | '\u{0670}'
        | '\u{0900}'..='\u{0902}' // Devanagari signs (partial)
        | '\u{093a}'..='\u{094f}'
    )
}

pub fn chars_per_second(cue: &QaCue) -> f64 {
    let secs = cue.duration_ms() as f64 / 1000.0;
    if secs <= 0.0 {
        return f64::INFINITY;
    }
    visible_chars(cue.text.trim()) as f64 / secs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Audience {
    Children,
    General,
    /// Fast dialogue / action; higher CPS tolerated.
    FastDialogue,
}

impl Audience {
    pub fn max_cps(&self) -> f64 {
        match self {
            Audience::Children => 13.0,
            Audience::General => 17.0,
            Audience::FastDialogue => 21.0,
        }
    }
    pub fn min_cue_ms(&self) -> u64 {
        match self {
            Audience::Children => 1200,
            _ => 800,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleQaOptions {
    pub audience: Audience,
    pub max_line_chars: usize,
    pub max_lines: usize,
    pub min_gap_ms: u64,
}

impl Default for SubtitleQaOptions {
    fn default() -> Self {
        SubtitleQaOptions {
            audience: Audience::General,
            max_line_chars: 42,
            max_lines: 2,
            min_gap_ms: 80,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleIssue {
    pub cue_index: usize,
    pub code: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleQaReport {
    pub issues: Vec<SubtitleIssue>,
    pub cue_count: usize,
    pub max_cps_seen: f64,
}

impl SubtitleQaReport {
    pub fn passed(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Full cue-list QA: order, overlap, gap, duration, CPS, line
/// length/count, empty text (D09/D17).
pub fn subtitle_qa(cues: &[QaCue], options: &SubtitleQaOptions) -> SubtitleQaReport {
    let mut issues = Vec::new();
    let mut max_cps = 0.0f64;
    for (i, cue) in cues.iter().enumerate() {
        let mut push = |code: &str, detail: String| {
            issues.push(SubtitleIssue {
                cue_index: i,
                code: code.to_string(),
                detail,
            });
        };
        if cue.end_ms <= cue.start_ms {
            push("cue.non_positive_duration", "end <= start".to_string());
        }
        if cue.text.trim().is_empty() {
            push("cue.empty_text", "cue has no text".to_string());
        }
        if cue.duration_ms() > 0 && cue.duration_ms() < options.audience.min_cue_ms() {
            push(
                "cue.too_short",
                format!(
                    "{} ms < {} ms minimum",
                    cue.duration_ms(),
                    options.audience.min_cue_ms()
                ),
            );
        }
        let cps = chars_per_second(cue);
        if cps.is_finite() && cps > max_cps {
            max_cps = cps;
        }
        if cps > options.audience.max_cps() {
            push(
                "cue.reading_speed",
                format!("{cps:.1} cps > {:.0} cps", options.audience.max_cps()),
            );
        }
        let lines: Vec<&str> = cue.text.lines().collect();
        if lines.len() > options.max_lines {
            push(
                "cue.too_many_lines",
                format!("{} lines > {}", lines.len(), options.max_lines),
            );
        }
        for line in lines {
            if visible_chars(line) > options.max_line_chars {
                push(
                    "cue.line_too_long",
                    format!("{} chars > {}", visible_chars(line), options.max_line_chars),
                );
            }
        }
        if i > 0 {
            let prev = &cues[i - 1];
            if cue.start_ms < prev.start_ms {
                push("cue.out_of_order", "starts before previous cue".to_string());
            } else if cue.start_ms < prev.end_ms {
                push(
                    "cue.overlap",
                    format!("overlaps previous by {} ms", prev.end_ms - cue.start_ms),
                );
            } else if cue.start_ms - prev.end_ms < options.min_gap_ms {
                push(
                    "cue.gap_too_small",
                    format!(
                        "gap {} ms < {} ms",
                        cue.start_ms - prev.end_ms,
                        options.min_gap_ms
                    ),
                );
            }
        }
    }
    SubtitleQaReport {
        issues,
        cue_count: cues.len(),
        max_cps_seen: max_cps,
    }
}

// ---------------------------------------------------------------- placement/contrast

/// Title-safe rectangle in normalized coordinates (D17).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SafeArea {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub fn title_safe_area() -> SafeArea {
    SafeArea {
        x: 0.05,
        y: 0.05,
        width: 0.90,
        height: 0.90,
    }
}

impl SafeArea {
    pub fn contains(&self, x: f64, y: f64, w: f64, h: f64) -> bool {
        x >= self.x && y >= self.y && x + w <= self.x + self.width && y + h <= self.y + self.height
    }
    /// Clamp a box into the safe area, preserving size when possible.
    pub fn clamp_box(&self, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
        let cx = x.clamp(self.x, (self.x + self.width - w).max(self.x));
        let cy = y.clamp(self.y, (self.y + self.height - h).max(self.y));
        (cx, cy)
    }
}

/// WCAG relative luminance + contrast ratio for subtitle text
/// over a background plate (accessibility, D17).
pub fn relative_luminance(r: u8, g: u8, b: u8) -> f64 {
    fn lin(c: u8) -> f64 {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

pub fn contrast_ratio(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f64 {
    let l1 = relative_luminance(fg.0, fg.1, fg.2);
    let l2 = relative_luminance(bg.0, bg.1, bg.2);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Subtitles are large text: WCAG AA large = 3.0, AAA large = 4.5.
pub fn subtitle_contrast_ok(fg: (u8, u8, u8), bg: (u8, u8, u8), aaa: bool) -> bool {
    contrast_ratio(fg, bg) >= if aaa { 4.5 } else { 3.0 }
}

// ---------------------------------------------------------------- tracks

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleTrackPlan {
    pub language: String,
    pub is_default: bool,
    pub is_forced: bool,
    pub cue_count: usize,
}

/// Track-set rules: at most one default, forced tracks are never
/// the default full track, languages are unique, no empty tracks.
pub fn validate_track_set(tracks: &[SubtitleTrackPlan]) -> Vec<String> {
    let mut problems = Vec::new();
    let defaults = tracks.iter().filter(|t| t.is_default).count();
    if defaults > 1 {
        problems.push(format!("{defaults} default subtitle tracks"));
    }
    let mut seen: Vec<String> = Vec::new();
    for t in tracks {
        let lang = t.language.to_ascii_lowercase();
        if seen.contains(&lang) {
            problems.push(format!("duplicate subtitle language {}", t.language));
        }
        seen.push(lang);
        if t.cue_count == 0 {
            problems.push(format!("subtitle track {} has no cues", t.language));
        }
        if t.is_forced && t.is_default {
            problems.push(format!(
                "forced track {} must not be the default",
                t.language
            ));
        }
    }
    problems
}

// ---------------------------------------------------------------- karaoke/script

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KaraokeWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Karaoke word timings must be ordered, non-overlapping, and
/// inside their cue (Wave 20 ASS karaoke, judged here).
pub fn validate_karaoke(cue: &QaCue, words: &[KaraokeWord]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if w.end_ms <= w.start_ms {
            problems.push(format!("word {i} has non-positive duration"));
        }
        if w.start_ms < cue.start_ms || w.end_ms > cue.end_ms {
            problems.push(format!("word {i} outside cue bounds"));
        }
        if i > 0 && w.start_ms < words[i - 1].end_ms {
            problems.push(format!("word {i} overlaps previous word"));
        }
    }
    problems
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ScriptKind {
    Latin,
    Bengali,
    Arabic,
    Devanagari,
    Cjk,
    Other,
}

/// Coarse script detection for font-coverage planning. A cue may
/// mix scripts; all present scripts are returned, sorted.
pub fn scripts_present(text: &str) -> Vec<ScriptKind> {
    let mut found: Vec<ScriptKind> = Vec::new();
    for c in text.chars() {
        let kind = match c {
            'a'..='z' | 'A'..='Z' | '\u{00c0}'..='\u{024f}' => Some(ScriptKind::Latin),
            '\u{0980}'..='\u{09ff}' => Some(ScriptKind::Bengali),
            '\u{0600}'..='\u{06ff}' => Some(ScriptKind::Arabic),
            '\u{0900}'..='\u{097f}' => Some(ScriptKind::Devanagari),
            '\u{4e00}'..='\u{9fff}' | '\u{3040}'..='\u{30ff}' => Some(ScriptKind::Cjk),
            c if c.is_alphabetic() => Some(ScriptKind::Other),
            _ => None,
        };
        if let Some(k) = kind {
            if !found.contains(&k) {
                found.push(k);
            }
        }
    }
    found.sort();
    found
}

/// Bundled-font coverage as modelled: Latin + Bengali are embedded
/// in rm-compositor; other scripts need a supplied font file.
pub fn script_covered_by_bundled_fonts(script: ScriptKind) -> bool {
    matches!(script, ScriptKind::Latin | ScriptKind::Bengali)
}

pub fn uncovered_scripts(text: &str) -> Vec<ScriptKind> {
    scripts_present(text)
        .into_iter()
        .filter(|s| !script_covered_by_bundled_fonts(*s))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: u64, end: u64, text: &str) -> QaCue {
        QaCue {
            start_ms: start,
            end_ms: end,
            text: text.to_string(),
            speaker: None,
        }
    }

    #[test]
    fn visible_chars_discounts_combining_marks() {
        assert_eq!(visible_chars("hello"), 5);
        // স্কুলে = স ্ ক ু ল ে : virama + vowel signs are combining.
        let bangla = "স্কুলে";
        assert!(visible_chars(bangla) < bangla.chars().count());
        assert_eq!(visible_chars(bangla), 3);
        assert_eq!(visible_chars(""), 0);
    }

    #[test]
    fn qa_passes_clean_and_flags_problems() {
        let opts = SubtitleQaOptions::default();
        let clean = vec![
            cue(0, 2000, "Hello, friend."),
            cue(2200, 4200, "We go to school."),
        ];
        let report = subtitle_qa(&clean, &opts);
        assert!(report.passed(), "{:?}", report.issues);
        assert_eq!(report.cue_count, 2);

        let bad = vec![
            cue(
                0,
                500,
                "This line is far too fast to read comfortably at all",
            ),
            cue(400, 900, ""),
            cue(950, 3000, "one\ntwo\nthree"),
        ];
        let report = subtitle_qa(&bad, &opts);
        assert!(!report.passed());
        let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"cue.too_short"));
        assert!(codes.contains(&"cue.reading_speed"));
        assert!(codes.contains(&"cue.overlap"));
        assert!(codes.contains(&"cue.empty_text"));
        assert!(codes.contains(&"cue.too_many_lines"));
        assert!(report.max_cps_seen > 17.0);
    }

    #[test]
    fn audience_bands_differ() {
        assert!(Audience::Children.max_cps() < Audience::General.max_cps());
        assert!(Audience::General.max_cps() < Audience::FastDialogue.max_cps());
        let c = cue(0, 2000, "123456789012345678901234567890"); // 15 cps
        assert!((chars_per_second(&c) - 15.0).abs() < 1e-9);
        assert_eq!(chars_per_second(&cue(100, 100, "x")), f64::INFINITY);
    }

    #[test]
    fn safe_area_and_contrast() {
        let safe = title_safe_area();
        assert!(safe.contains(0.1, 0.8, 0.8, 0.1));
        assert!(!safe.contains(0.0, 0.8, 0.8, 0.1));
        let (x, y) = safe.clamp_box(-1.0, 2.0, 0.5, 0.1);
        assert_eq!(x, 0.05);
        assert!((y - 0.85).abs() < 1e-9);
        assert!((contrast_ratio((255, 255, 255), (0, 0, 0)) - 21.0).abs() < 0.1);
        assert!(subtitle_contrast_ok((255, 255, 255), (0, 0, 0), true));
        assert!(!subtitle_contrast_ok(
            (128, 128, 128),
            (140, 140, 140),
            false
        ));
    }

    #[test]
    fn track_set_rules() {
        let ok = vec![
            SubtitleTrackPlan {
                language: "bn".into(),
                is_default: true,
                is_forced: false,
                cue_count: 10,
            },
            SubtitleTrackPlan {
                language: "en".into(),
                is_default: false,
                is_forced: false,
                cue_count: 10,
            },
        ];
        assert!(validate_track_set(&ok).is_empty());
        let bad = vec![
            SubtitleTrackPlan {
                language: "bn".into(),
                is_default: true,
                is_forced: true,
                cue_count: 0,
            },
            SubtitleTrackPlan {
                language: "BN".into(),
                is_default: true,
                is_forced: false,
                cue_count: 5,
            },
        ];
        let problems = validate_track_set(&bad);
        assert_eq!(problems.len(), 4);
    }

    #[test]
    fn karaoke_and_scripts() {
        let c = cue(1000, 3000, "hello brave world");
        let words = vec![
            KaraokeWord {
                text: "hello".into(),
                start_ms: 1000,
                end_ms: 1600,
            },
            KaraokeWord {
                text: "brave".into(),
                start_ms: 1600,
                end_ms: 2200,
            },
            KaraokeWord {
                text: "world".into(),
                start_ms: 2200,
                end_ms: 3000,
            },
        ];
        assert!(validate_karaoke(&c, &words).is_empty());
        let bad = vec![KaraokeWord {
            text: "x".into(),
            start_ms: 500,
            end_ms: 400,
        }];
        assert_eq!(validate_karaoke(&c, &bad).len(), 2);
        assert_eq!(scripts_present("Hello"), vec![ScriptKind::Latin]);
        assert_eq!(
            scripts_present("Hello বন্ধু"),
            vec![ScriptKind::Latin, ScriptKind::Bengali]
        );
        assert!(uncovered_scripts("বন্ধু").is_empty());
        assert_eq!(uncovered_scripts("مرحبا"), vec![ScriptKind::Arabic]);
    }
}
