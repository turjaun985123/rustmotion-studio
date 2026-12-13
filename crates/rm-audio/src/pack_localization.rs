//! Localization pipeline (audio half), supporting Plan 3
//! G16/G17: dubbed-track planning, dialogue timing fit, locale
//! fallback, and per-locale mix completeness.
//!
//! Pure logic: the compositor pack owns subtitle-side
//! localization; this module owns the audio side. No recording,
//! synthesis, or I/O. Not wired into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- locales

/// Normalize a BCP-47-ish tag: language lowercase, region
/// uppercase (`bn-bd` -> `bn-BD`). Returns None for malformed tags.
pub fn normalize_locale(tag: &str) -> Option<String> {
    let tag = tag.trim();
    if tag.is_empty() || tag.len() > 35 {
        return None;
    }
    let mut parts = tag.split('-');
    let lang = parts.next()?;
    if lang.len() < 2 || lang.len() > 3 || !lang.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut out = lang.to_ascii_lowercase();
    for part in parts {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        out.push('-');
        if part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()) {
            out.push_str(&part.to_ascii_uppercase());
        } else if part.len() == 4 && part.chars().all(|c| c.is_ascii_alphabetic()) {
            // Script subtag: Titlecase.
            let lower = part.to_ascii_lowercase();
            let mut chars = lower.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
        } else {
            out.push_str(&part.to_ascii_lowercase());
        }
    }
    Some(out)
}

/// Fallback chain for a locale: itself, then language-only, then
/// the production default. `bn-BD` -> [bn-BD, bn, en].
pub fn locale_fallback_chain(locale: &str, default_locale: &str) -> Vec<String> {
    let mut chain = Vec::new();
    if let Some(norm) = normalize_locale(locale) {
        chain.push(norm.clone());
        if let Some(lang) = norm.split('-').next() {
            if lang != norm {
                chain.push(lang.to_string());
            }
        }
    }
    if let Some(def) = normalize_locale(default_locale) {
        if !chain.contains(&def) {
            chain.push(def);
        }
    }
    chain
}

/// Pick the first available locale in the fallback chain.
pub fn resolve_locale<'a>(
    requested: &str,
    available: &'a [String],
    default_locale: &str,
) -> Option<&'a String> {
    for candidate in locale_fallback_chain(requested, default_locale) {
        if let Some(found) = available
            .iter()
            .find(|a| normalize_locale(a).as_deref() == Some(candidate.as_str()))
        {
            return Some(found);
        }
    }
    None
}

/// Whether a locale is written right-to-left (common RTL languages;
/// a planning table, not a full CLDR database).
pub fn locale_is_rtl(locale: &str) -> bool {
    let lang = locale
        .split('-')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        lang.as_str(),
        "ar" | "fa" | "ur" | "he" | "ps" | "sd" | "ug" | "yi" | "dv" | "ckb"
    )
}

// ---------------------------------------------------------------- dubbing

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogueLine {
    pub id: String,
    pub start_secs: f64,
    pub end_secs: f64,
    pub source_text: String,
}

impl DialogueLine {
    pub fn duration_secs(&self) -> f64 {
        (self.end_secs - self.start_secs).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimingFit {
    /// Translated line fits the slot at natural pace.
    Fits,
    /// Fits with modest time-stretch / faster delivery.
    Stretch,
    /// Too long: rewrite, extend slot, or accept overlap risk.
    TooLong,
    /// Much shorter than slot: pauses or added words needed.
    TooShort,
}

/// Estimate spoken duration from character count. `chars_per_sec`
/// is language/performer dependent; callers supply it (Bangla and
/// English differ, and this module does not pretend otherwise).
pub fn estimated_speech_secs(text: &str, chars_per_sec: f64) -> f64 {
    if chars_per_sec <= 0.0 {
        return 0.0;
    }
    let chars = text.chars().filter(|c| !c.is_whitespace()).count();
    chars as f64 / chars_per_sec
}

pub fn timing_fit(line: &DialogueLine, translated_text: &str, chars_per_sec: f64) -> TimingFit {
    let slot = line.duration_secs();
    if slot <= 0.0 {
        return TimingFit::TooLong;
    }
    let est = estimated_speech_secs(translated_text, chars_per_sec);
    let ratio = est / slot;
    if ratio > 1.25 {
        TimingFit::TooLong
    } else if ratio > 1.0 {
        TimingFit::Stretch
    } else if ratio < 0.55 {
        TimingFit::TooShort
    } else {
        TimingFit::Fits
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DubPlan {
    pub locale: String,
    pub lines_total: usize,
    pub lines_recorded: usize,
    pub fits: usize,
    pub stretch: usize,
    pub too_long: usize,
    pub too_short: usize,
}

impl DubPlan {
    pub fn coverage_fraction(&self) -> f64 {
        if self.lines_total == 0 {
            return 1.0;
        }
        self.lines_recorded as f64 / self.lines_total as f64
    }
    /// Ready to mix when every line is recorded and none is
    /// unacceptably long (stretch is a judgement call, allowed).
    pub fn ready_to_mix(&self) -> bool {
        self.lines_recorded >= self.lines_total && self.too_long == 0
    }
}

/// Build a dub plan from lines + translations (id -> text) +
/// recorded ids. Missing translations count as unrecorded.
pub fn dub_plan(
    locale: &str,
    lines: &[DialogueLine],
    translations: &BTreeMap<String, String>,
    recorded_ids: &[String],
    chars_per_sec: f64,
) -> DubPlan {
    let mut plan = DubPlan {
        locale: normalize_locale(locale).unwrap_or_else(|| locale.to_string()),
        lines_total: lines.len(),
        lines_recorded: 0,
        fits: 0,
        stretch: 0,
        too_long: 0,
        too_short: 0,
    };
    for line in lines {
        if recorded_ids.contains(&line.id) {
            plan.lines_recorded += 1;
        }
        if let Some(text) = translations.get(&line.id) {
            match timing_fit(line, text, chars_per_sec) {
                TimingFit::Fits => plan.fits += 1,
                TimingFit::Stretch => plan.stretch += 1,
                TimingFit::TooLong => plan.too_long += 1,
                TimingFit::TooShort => plan.too_short += 1,
            }
        }
    }
    plan
}

// ---------------------------------------------------------------- mix completeness

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocaleMix {
    pub locale: String,
    pub has_dialogue: bool,
    pub has_music_and_effects: bool,
    pub has_full_mix: bool,
    pub loudness_checked: bool,
    pub sync_checked: bool,
}

impl LocaleMix {
    pub fn missing(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if !self.has_dialogue {
            missing.push("dialogue");
        }
        if !self.has_music_and_effects {
            missing.push("m-and-e");
        }
        if !self.has_full_mix {
            missing.push("full-mix");
        }
        if !self.loudness_checked {
            missing.push("loudness-qa");
        }
        if !self.sync_checked {
            missing.push("sync-qa");
        }
        missing
    }
    pub fn complete(&self) -> bool {
        self.missing().is_empty()
    }
}

/// Delivery completeness across locales: returns blockers per
/// locale, keyed by normalized locale, only for incomplete ones.
pub fn locale_delivery_blockers(mixes: &[LocaleMix]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for mix in mixes {
        let missing = mix.missing();
        if !missing.is_empty() {
            let key = normalize_locale(&mix.locale).unwrap_or_else(|| mix.locale.clone());
            out.insert(
                key,
                missing.iter().map(|m| m.to_string()).collect(),
            );
        }
    }
    out
}

/// Text expansion planning factor versus English source text
/// (rough industry planning numbers; measured fit above wins).
pub fn expansion_factor(locale: &str) -> f64 {
    let lang = locale.split('-').next().unwrap_or("").to_ascii_lowercase();
    match lang.as_str() {
        "en" => 1.0,
        "bn" | "hi" | "ta" | "te" => 1.15,
        "de" | "nl" | "fi" => 1.30,
        "fr" | "es" | "pt" | "it" => 1.20,
        "ar" | "fa" | "ur" => 1.25,
        "ja" | "zh" | "ko" => 0.85,
        _ => 1.20,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_normalization_and_fallback() {
        assert_eq!(normalize_locale("bn-bd").as_deref(), Some("bn-BD"));
        assert_eq!(normalize_locale("EN").as_deref(), Some("en"));
        assert_eq!(normalize_locale("zh-hans-cn").as_deref(), Some("zh-Hans-CN"));
        assert_eq!(normalize_locale(""), None);
        assert_eq!(normalize_locale("english"), None);
        assert_eq!(normalize_locale("bn--BD"), None);
        assert_eq!(
            locale_fallback_chain("bn-BD", "en"),
            vec!["bn-BD", "bn", "en"]
        );
        assert_eq!(locale_fallback_chain("en", "en"), vec!["en"]);
        let available = vec!["bn".to_string(), "en".to_string()];
        assert_eq!(
            resolve_locale("bn-BD", &available, "en").map(|s| s.as_str()),
            Some("bn")
        );
        assert_eq!(
            resolve_locale("fr", &available, "en").map(|s| s.as_str()),
            Some("en")
        );
        assert!(locale_is_rtl("ar-EG"));
        assert!(!locale_is_rtl("bn-BD"));
    }

    fn line(id: &str, start: f64, end: f64) -> DialogueLine {
        DialogueLine {
            id: id.into(),
            start_secs: start,
            end_secs: end,
            source_text: "source".into(),
        }
    }

    #[test]
    fn timing_fit_bands() {
        let slot = line("l1", 0.0, 2.0);
        // 30 non-space chars at 15 cps = 2.0s: fits exactly.
        assert_eq!(timing_fit(&slot, &"a".repeat(30), 15.0), TimingFit::Fits);
        assert_eq!(timing_fit(&slot, &"a".repeat(36), 15.0), TimingFit::Stretch);
        assert_eq!(timing_fit(&slot, &"a".repeat(60), 15.0), TimingFit::TooLong);
        assert_eq!(timing_fit(&slot, "hi", 15.0), TimingFit::TooShort);
        assert_eq!(estimated_speech_secs("a b c", 3.0), 1.0);
        assert_eq!(estimated_speech_secs("abc", 0.0), 0.0);
    }

    #[test]
    fn dub_plan_coverage_and_readiness() {
        let lines = vec![line("l1", 0.0, 2.0), line("l2", 2.0, 4.0)];
        let translations: BTreeMap<String, String> = [
            ("l1".to_string(), "a".repeat(30)),
            ("l2".to_string(), "a".repeat(90)),
        ]
        .into_iter()
        .collect();
        let plan = dub_plan(
            "bn-bd",
            &lines,
            &translations,
            &["l1".to_string()],
            15.0,
        );
        assert_eq!(plan.locale, "bn-BD");
        assert_eq!(plan.coverage_fraction(), 0.5);
        assert_eq!(plan.too_long, 1);
        assert!(!plan.ready_to_mix());
        let done = dub_plan(
            "bn",
            &lines[..1],
            &translations,
            &["l1".to_string()],
            15.0,
        );
        assert!(done.ready_to_mix());
    }

    #[test]
    fn locale_mix_blockers() {
        let mixes = vec![
            LocaleMix {
                locale: "en".into(),
                has_dialogue: true,
                has_music_and_effects: true,
                has_full_mix: true,
                loudness_checked: true,
                sync_checked: true,
            },
            LocaleMix {
                locale: "bn-bd".into(),
                has_dialogue: true,
                has_music_and_effects: false,
                has_full_mix: false,
                loudness_checked: false,
                sync_checked: true,
            },
        ];
        let blockers = locale_delivery_blockers(&mixes);
        assert_eq!(blockers.len(), 1);
        assert_eq!(
            blockers.get("bn-BD").unwrap(),
            &vec!["m-and-e", "full-mix", "loudness-qa"]
        );
        assert!(mixes[0].complete());
        assert!(expansion_factor("de") > expansion_factor("en"));
        assert!(expansion_factor("ja") < 1.0);
    }
}
