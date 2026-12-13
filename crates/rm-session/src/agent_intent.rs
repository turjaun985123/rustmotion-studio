//! Agentic Studio pack (Plan 3, domain A): natural-language
//! production intent.
//!
//! Covers A02 (RM-2051..RM-2100) at the pure-logic layer.
//! Phase A write-all: not yet wired into `lib.rs`; Phase B adds
//! the `mod` line and runs CI. Self-contained (std + serde),
//! no I/O, no clock, no randomness.
//!
//! Outcome (D01): a free-text request becomes an explicit
//! production goal — deliverable, duration, aspect, language,
//! hard constraints, recorded assumptions, and the questions
//! that must be answered before work starts. The parser never
//! invents silently: every default it applies is listed in
//! `assumptions`, and every gap it cannot fill is listed in
//! `open_questions` (D15 provenance of intent).
//!
//! Non-goals: LLM inference, translation, or creative writing.
//! This is the deterministic floor under any model: keyword,
//! number and pattern extraction with stable rules (D11).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_INTENT_SCHEMA_VERSION: u32 = 1;

/// What the user wants produced (D02 domain model).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliverableKind {
    ShortVideo,
    Film,
    Scene,
    PreviewStill,
    RenderExport,
    Script,
    Review,
    Unknown,
}

impl DeliverableKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            DeliverableKind::ShortVideo => "short_video",
            DeliverableKind::Film => "film",
            DeliverableKind::Scene => "scene",
            DeliverableKind::PreviewStill => "preview_still",
            DeliverableKind::RenderExport => "render_export",
            DeliverableKind::Script => "script",
            DeliverableKind::Review => "review",
            DeliverableKind::Unknown => "unknown",
        }
    }
}

/// Language detected in the request text itself (D17). Bangla
/// is detected by the Bengali Unicode block, not by guessing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntentLanguage {
    English,
    Bangla,
    Mixed,
    Unknown,
}

/// Aspect ratio as a reduced pair, e.g. (16, 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspectRatio {
    pub width: u32,
    pub height: u32,
}

impl AspectRatio {
    pub fn new(width: u32, height: u32) -> Option<AspectRatio> {
        if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
            return None;
        }
        let g = gcd(width, height);
        Some(AspectRatio {
            width: width / g,
            height: height / g,
        })
    }

    pub fn is_vertical(&self) -> bool {
        self.height > self.width
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

/// A hard constraint extracted from the request. `negated`
/// marks "must not / never / no X" phrasing (D09 checks later
/// enforce these; here they are only made explicit).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentConstraint {
    pub text: String,
    pub negated: bool,
}

/// The structured production goal (D02). All fields are plain
/// data so the intent can be journaled, diffed and resumed
/// (A11 continuity overlap).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductionIntent {
    pub schema_version: u32,
    pub raw_text: String,
    pub goal: String,
    pub deliverable: DeliverableKind,
    pub duration_seconds: Option<u32>,
    pub aspect: Option<AspectRatio>,
    pub language: IntentLanguage,
    pub constraints: Vec<IntentConstraint>,
    pub assumptions: Vec<String>,
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntentError {
    EmptyRequest,
    RequestTooLong,
    ContradictoryDuration,
    ContradictoryAspect,
}

impl IntentError {
    pub const fn code(&self) -> &'static str {
        match self {
            IntentError::EmptyRequest => "agent.empty_request",
            IntentError::RequestTooLong => "agent.request_too_long",
            IntentError::ContradictoryDuration => "agent.contradictory_duration",
            IntentError::ContradictoryAspect => "agent.contradictory_aspect",
        }
    }
}

impl std::fmt::Display for IntentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for IntentError {}

/// Upper bound on request size (D13 memory budget): intent
/// parsing must stay cheap and bounded.
pub const MAX_INTENT_CHARS: usize = 8_000;

fn contains_word(haystack_lower: &str, word: &str) -> bool {
    haystack_lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|token| token == word)
}

fn detect_language(text: &str) -> IntentLanguage {
    let mut bangla = 0usize;
    let mut latin = 0usize;
    for ch in text.chars() {
        if ('\u{0980}'..='\u{09FF}').contains(&ch) {
            bangla += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }
    match (bangla > 0, latin > 0) {
        (true, true) => IntentLanguage::Mixed,
        (true, false) => IntentLanguage::Bangla,
        (false, true) => IntentLanguage::English,
        (false, false) => IntentLanguage::Unknown,
    }
}

fn detect_deliverable(lower: &str) -> DeliverableKind {
    // Order matters: most specific first.
    if contains_word(lower, "shorts") || contains_word(lower, "reels") || lower.contains("9:16") {
        return DeliverableKind::ShortVideo;
    }
    if contains_word(lower, "still")
        || contains_word(lower, "thumbnail")
        || contains_word(lower, "poster")
    {
        return DeliverableKind::PreviewStill;
    }
    if contains_word(lower, "review")
        || contains_word(lower, "critique")
        || contains_word(lower, "audit")
    {
        return DeliverableKind::Review;
    }
    if contains_word(lower, "rmscript") || contains_word(lower, "script") {
        return DeliverableKind::Script;
    }
    if contains_word(lower, "render")
        || contains_word(lower, "export")
        || contains_word(lower, "mp4")
    {
        return DeliverableKind::RenderExport;
    }
    if contains_word(lower, "film")
        || contains_word(lower, "movie")
        || contains_word(lower, "episode")
    {
        return DeliverableKind::Film;
    }
    if contains_word(lower, "scene") || contains_word(lower, "shot") {
        return DeliverableKind::Scene;
    }
    if contains_word(lower, "video")
        || contains_word(lower, "animation")
        || contains_word(lower, "short")
    {
        return DeliverableKind::ShortVideo;
    }
    DeliverableKind::Unknown
}

/// Extract every duration mention in seconds: `60s`, `60 sec`,
/// `2 minutes`, `1.5 min`, `90 seconds`. Fractional minutes are
/// rounded to the nearest second.
fn extract_durations(lower: &str) -> Vec<u32> {
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let trimmed = token.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | '(' | ')'));
        // Attached form: 60s / 90sec / 2min
        for (suffix, mult) in [
            ("seconds", 1.0f64),
            ("second", 1.0),
            ("secs", 1.0),
            ("sec", 1.0),
            ("minutes", 60.0),
            ("minute", 60.0),
            ("mins", 60.0),
            ("min", 60.0),
            ("s", 1.0),
        ] {
            if let Some(num) = trimmed.strip_suffix(suffix) {
                if let Ok(value) = num.parse::<f64>() {
                    if value > 0.0 && value <= 86_400.0 {
                        found.push((value * mult).round() as u32);
                    }
                }
                break;
            }
        }
        // Spaced form: "60 seconds" / "2 minutes"
        if let Ok(value) = trimmed.parse::<f64>() {
            if let Some(next) = tokens.get(i + 1) {
                let unit = next.trim_matches(|c: char| matches!(c, ',' | '.' | ';'));
                let mult = match unit {
                    "s" | "sec" | "secs" | "second" | "seconds" => Some(1.0),
                    "min" | "mins" | "minute" | "minutes" => Some(60.0),
                    _ => None,
                };
                if let Some(mult) = mult {
                    if value > 0.0 && value <= 86_400.0 {
                        found.push((value * mult).round() as u32);
                    }
                }
            }
        }
    }
    found
}

fn extract_aspects(text: &str) -> Vec<AspectRatio> {
    let mut found = Vec::new();
    for token in text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')')) {
        let mut parts = token.split(':');
        let (Some(w), Some(h)) = (parts.next(), parts.next()) else {
            continue;
        };
        if parts.next().is_some() {
            continue;
        }
        if let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>()) {
            if let Some(aspect) = AspectRatio::new(w, h) {
                // Reject clock-like or tiny ratios that are not
                // plausible frame aspects (1:1 .. 21:9 and
                // vertical mirrors).
                let ratio = aspect.width as f64 / aspect.height as f64;
                if (0.4..=2.6).contains(&ratio) {
                    found.push(aspect);
                }
            }
        }
    }
    found
}

fn extract_constraints(text: &str) -> Vec<IntentConstraint> {
    let mut constraints = Vec::new();
    for sentence in text.split(['.', ';', '\n']) {
        let trimmed = sentence.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        let negated = lower.contains("must not")
            || lower.contains("never ")
            || lower.starts_with("no ")
            || lower.contains("without ")
            || lower.contains("don't")
            || lower.contains("do not");
        let imperative = lower.contains("must ")
            || lower.contains("only ")
            || lower.contains("always ")
            || lower.contains("keep ")
            || negated;
        if imperative {
            constraints.push(IntentConstraint {
                text: trimmed.to_string(),
                negated,
            });
        }
    }
    constraints
}

/// Parse a request into a structured intent (A02 core).
/// Contradictions (two different durations/aspects) are errors,
/// never silently resolved (D09/D10).
pub fn parse_intent(text: &str) -> Result<ProductionIntent, IntentError> {
    let raw = text.trim();
    if raw.is_empty() {
        return Err(IntentError::EmptyRequest);
    }
    if raw.chars().count() > MAX_INTENT_CHARS {
        return Err(IntentError::RequestTooLong);
    }
    let lower = raw.to_lowercase();
    let deliverable = detect_deliverable(&lower);
    let language = detect_language(raw);

    let mut durations = extract_durations(&lower);
    durations.sort_unstable();
    durations.dedup();
    if durations.len() > 1 {
        return Err(IntentError::ContradictoryDuration);
    }
    let duration_seconds = durations.first().copied();

    let mut aspects = extract_aspects(raw);
    aspects.sort_by_key(|a| (a.width, a.height));
    aspects.dedup();
    if aspects.len() > 1 {
        return Err(IntentError::ContradictoryAspect);
    }
    let mut aspect = aspects.first().copied();

    let constraints = extract_constraints(raw);
    let mut assumptions = Vec::new();
    let mut open_questions = Vec::new();

    if aspect.is_none() {
        match deliverable {
            DeliverableKind::ShortVideo => {
                aspect = AspectRatio::new(9, 16);
                assumptions.push("aspect assumed 9:16 for short video".to_string());
            }
            DeliverableKind::Film | DeliverableKind::Scene | DeliverableKind::RenderExport => {
                aspect = AspectRatio::new(16, 9);
                assumptions.push("aspect assumed 16:9".to_string());
            }
            _ => open_questions.push("what aspect ratio should the output use?".to_string()),
        }
    }
    if duration_seconds.is_none()
        && matches!(
            deliverable,
            DeliverableKind::ShortVideo | DeliverableKind::Film | DeliverableKind::RenderExport
        )
    {
        open_questions.push("what duration should the output be?".to_string());
    }
    if deliverable == DeliverableKind::Unknown {
        open_questions.push(
            "what deliverable is wanted (short, film, scene, still, render, script, review)?"
                .to_string(),
        );
    }
    if language == IntentLanguage::Unknown {
        open_questions.push("what language should on-screen text use?".to_string());
    }

    // Goal: first sentence, bounded.
    let goal = raw
        .split(['.', '\n'])
        .next()
        .unwrap_or(raw)
        .trim()
        .chars()
        .take(280)
        .collect::<String>();

    Ok(ProductionIntent {
        schema_version: AGENT_INTENT_SCHEMA_VERSION,
        raw_text: raw.to_string(),
        goal,
        deliverable,
        duration_seconds,
        aspect,
        language,
        constraints,
        assumptions,
        open_questions,
    })
}

impl ProductionIntent {
    /// Ready to plan when nothing material is unanswered.
    pub fn is_actionable(&self) -> bool {
        self.deliverable != DeliverableKind::Unknown && self.open_questions.is_empty()
    }

    /// One-paragraph summary for handoffs and approval dialogs
    /// (A19/A12 overlap, D26 documentation surface).
    pub fn summary(&self) -> String {
        let duration = match self.duration_seconds {
            Some(s) => format!("{s}s"),
            None => "duration unset".to_string(),
        };
        let aspect = match self.aspect {
            Some(a) => format!("{}:{}", a.width, a.height),
            None => "aspect unset".to_string(),
        };
        format!(
            "{} ({}, {}): {}",
            self.deliverable.as_str(),
            duration,
            aspect,
            self.goal
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_short_request() {
        let intent = parse_intent(
            "Make a 60s vertical short about a fox. Must keep subtitles simple. Never add audio.",
        )
        .unwrap();
        assert_eq!(intent.deliverable, DeliverableKind::ShortVideo);
        assert_eq!(intent.duration_seconds, Some(60));
        assert_eq!(intent.aspect, AspectRatio::new(9, 16));
        assert!(intent.is_actionable());
        assert_eq!(intent.constraints.len(), 2);
        assert!(intent.constraints.iter().any(|c| c.negated));
    }

    #[test]
    fn parses_film_with_minutes_and_aspect() {
        let intent = parse_intent("A 3 minute film in 16:9 about the chamber").unwrap();
        assert_eq!(intent.deliverable, DeliverableKind::Film);
        assert_eq!(intent.duration_seconds, Some(180));
        assert_eq!(intent.aspect, AspectRatio::new(16, 9));
        assert!(intent.assumptions.is_empty());
    }

    #[test]
    fn contradictions_are_errors() {
        assert_eq!(
            parse_intent("a 60s short, actually 90 seconds"),
            Err(IntentError::ContradictoryDuration)
        );
        assert_eq!(
            parse_intent("film in 16:9 and also 9:16"),
            Err(IntentError::ContradictoryAspect)
        );
    }

    #[test]
    fn same_duration_twice_is_fine() {
        let intent = parse_intent("60s short, exactly 60 seconds").unwrap();
        assert_eq!(intent.duration_seconds, Some(60));
    }

    #[test]
    fn bangla_and_mixed_detection() {
        assert_eq!(detect_language("আমি স্কুলে যাচ্ছি"), IntentLanguage::Bangla);
        assert_eq!(detect_language("make দৃশ্য scene"), IntentLanguage::Mixed);
        assert_eq!(detect_language("12345"), IntentLanguage::Unknown);
    }

    #[test]
    fn unknown_deliverable_asks_questions() {
        let intent = parse_intent("do the thing with the stuff").unwrap();
        assert_eq!(intent.deliverable, DeliverableKind::Unknown);
        assert!(!intent.is_actionable());
        assert!(!intent.open_questions.is_empty());
    }

    #[test]
    fn empty_and_oversized_rejected() {
        assert_eq!(parse_intent("   "), Err(IntentError::EmptyRequest));
        let big = "x".repeat(MAX_INTENT_CHARS + 1);
        assert_eq!(parse_intent(&big), Err(IntentError::RequestTooLong));
    }

    #[test]
    fn aspect_reduction_and_vertical() {
        assert_eq!(
            AspectRatio::new(1920, 1080),
            Some(AspectRatio {
                width: 16,
                height: 9
            })
        );
        assert_eq!(
            AspectRatio::new(32, 18),
            Some(AspectRatio {
                width: 16,
                height: 9
            })
        );
        assert!(AspectRatio::new(9, 16).unwrap().is_vertical());
        assert_eq!(AspectRatio::new(0, 9), None);
    }

    #[test]
    fn summary_is_stable() {
        let intent = parse_intent("Make a 60s short about a fox").unwrap();
        assert!(intent.summary().starts_with("short_video (60s, 9:16):"));
    }
}
