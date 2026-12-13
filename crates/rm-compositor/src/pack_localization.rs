//! Localization pipeline (subtitle/text half), supporting Plan 3
//! G16/G17: string-table coverage, translation state machine,
//! per-locale subtitle completeness, and layout planning for
//! expanded/RTL text.
//!
//! Pure logic; the audio half lives in `rm-audio`'s
//! `pack_localization`. No translation service, no I/O. Not wired
//! into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- state

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranslationState {
    Untranslated,
    MachineDraft,
    InReview,
    Approved,
    /// Source changed after approval; needs re-review.
    Stale,
}

impl TranslationState {
    pub fn name(&self) -> &'static str {
        match self {
            TranslationState::Untranslated => "untranslated",
            TranslationState::MachineDraft => "machine_draft",
            TranslationState::InReview => "in_review",
            TranslationState::Approved => "approved",
            TranslationState::Stale => "stale",
        }
    }
    pub fn can_transition_to(&self, to: TranslationState) -> bool {
        use TranslationState::*;
        matches!(
            (self, to),
            (Untranslated, MachineDraft)
                | (Untranslated, InReview)
                | (MachineDraft, InReview)
                | (MachineDraft, Untranslated)
                | (InReview, Approved)
                | (InReview, MachineDraft)
                | (Approved, Stale)
                | (Stale, InReview)
                | (Stale, MachineDraft)
        )
    }
    /// Shippable only when approved (machine drafts never ship
    /// silently; that is a policy this model enforces).
    pub fn shippable(&self) -> bool {
        matches!(self, TranslationState::Approved)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalizedString {
    pub key: String,
    pub source: String,
    /// locale -> (text, state)
    pub translations: BTreeMap<String, (String, TranslationState)>,
}

impl LocalizedString {
    pub fn set_state(
        &mut self,
        locale: &str,
        to: TranslationState,
    ) -> Result<(), String> {
        let entry = self
            .translations
            .get_mut(locale)
            .ok_or_else(|| format!("no translation for {locale}"))?;
        if !entry.1.can_transition_to(to) {
            return Err(format!(
                "illegal translation transition {} -> {}",
                entry.1.name(),
                to.name()
            ));
        }
        entry.1 = to;
        Ok(())
    }
    /// Source edit marks every approved translation stale.
    pub fn source_changed(&mut self, new_source: &str) {
        self.source = new_source.to_string();
        for (_, state) in self.translations.values_mut() {
            if *state == TranslationState::Approved {
                *state = TranslationState::Stale;
            }
        }
    }
}

// ---------------------------------------------------------------- coverage

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocaleCoverage {
    pub locale: String,
    pub total: usize,
    pub approved: usize,
    pub in_review: usize,
    pub machine_draft: usize,
    pub stale: usize,
    pub missing: usize,
}

impl LocaleCoverage {
    pub fn approved_fraction(&self) -> f64 {
        if self.total == 0 {
            return 1.0;
        }
        self.approved as f64 / self.total as f64
    }
    pub fn complete(&self) -> bool {
        self.approved == self.total
    }
}

pub fn locale_coverage(strings: &[LocalizedString], locale: &str) -> LocaleCoverage {
    let mut cov = LocaleCoverage {
        locale: locale.to_string(),
        total: strings.len(),
        approved: 0,
        in_review: 0,
        machine_draft: 0,
        stale: 0,
        missing: 0,
    };
    for s in strings {
        match s.translations.get(locale) {
            None => cov.missing += 1,
            Some((_, TranslationState::Approved)) => cov.approved += 1,
            Some((_, TranslationState::InReview)) => cov.in_review += 1,
            Some((_, TranslationState::MachineDraft)) => cov.machine_draft += 1,
            Some((_, TranslationState::Stale)) => cov.stale += 1,
            Some((_, TranslationState::Untranslated)) => cov.missing += 1,
        }
    }
    cov
}

/// Locales that block a release at the given approved threshold.
pub fn release_blocking_locales(
    strings: &[LocalizedString],
    locales: &[&str],
    min_approved_fraction: f64,
) -> Vec<String> {
    let mut blocking: Vec<String> = locales
        .iter()
        .filter(|loc| locale_coverage(strings, loc).approved_fraction() < min_approved_fraction)
        .map(|loc| loc.to_string())
        .collect();
    blocking.sort();
    blocking
}

// ---------------------------------------------------------------- subtitle locales

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocaleSubtitles {
    pub locale: String,
    pub cue_count: usize,
    pub expected_cue_count: usize,
    pub qa_passed: bool,
    pub font_covered: bool,
}

impl LocaleSubtitles {
    pub fn blockers(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.cue_count < self.expected_cue_count {
            out.push(format!(
                "{}: {}/{} cues translated",
                self.locale, self.cue_count, self.expected_cue_count
            ));
        }
        if !self.qa_passed {
            out.push(format!("{}: subtitle QA not passed", self.locale));
        }
        if !self.font_covered {
            out.push(format!("{}: no font coverage for script", self.locale));
        }
        out
    }
    pub fn ready(&self) -> bool {
        self.blockers().is_empty()
    }
}

pub fn subtitle_delivery_blockers(locales: &[LocaleSubtitles]) -> Vec<String> {
    let mut out: Vec<String> = locales.iter().flat_map(|l| l.blockers()).collect();
    out.sort();
    out
}

// ---------------------------------------------------------------- layout planning

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutPlan {
    pub locale: String,
    pub rtl: bool,
    /// Planned text-box width multiplier vs source layout.
    pub width_factor: f64,
    /// Suggested font scale so expanded text still fits.
    pub font_scale: f64,
}

/// Plan layout for a locale given its expansion factor (from the
/// audio pack's table or measured). Width grows first; font only
/// shrinks below 0.85 when expansion is extreme, and never below
/// 0.75 (readability floor, D17).
pub fn layout_plan(locale: &str, expansion: f64, rtl: bool) -> LayoutPlan {
    let expansion = if expansion.is_finite() && expansion > 0.0 {
        expansion
    } else {
        1.0
    };
    let width_factor = expansion.min(1.4);
    let font_scale = if expansion <= 1.4 {
        1.0
    } else {
        (1.4 / expansion).max(0.75)
    };
    LayoutPlan {
        locale: locale.to_string(),
        rtl,
        width_factor,
        font_scale,
    }
}

/// Placeholder integrity: `{name}`-style tokens in the source must
/// all survive translation, in any order (word order changes).
pub fn placeholders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                if !name.is_empty()
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    out.push(name.to_string());
                }
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    out.sort();
    out
}

pub fn placeholder_problems(source: &str, translation: &str) -> Vec<String> {
    let want = placeholders(source);
    let got = placeholders(translation);
    let mut problems = Vec::new();
    for name in &want {
        if !got.contains(name) {
            problems.push(format!("missing placeholder {{{name}}}"));
        }
    }
    for name in &got {
        if !want.contains(name) {
            problems.push(format!("unknown placeholder {{{name}}}"));
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(key: &str, bn: Option<TranslationState>) -> LocalizedString {
        let mut translations = BTreeMap::new();
        if let Some(state) = bn {
            translations.insert("bn".to_string(), ("text".to_string(), state));
        }
        LocalizedString {
            key: key.into(),
            source: "Hello".into(),
            translations,
        }
    }

    #[test]
    fn translation_state_machine() {
        let mut s = string("greeting", Some(TranslationState::MachineDraft));
        assert!(!TranslationState::MachineDraft.shippable());
        assert!(s.set_state("bn", TranslationState::Approved).is_err());
        s.set_state("bn", TranslationState::InReview).unwrap();
        s.set_state("bn", TranslationState::Approved).unwrap();
        assert!(s.translations["bn"].1.shippable());
        s.source_changed("Hello again");
        assert_eq!(s.translations["bn"].1, TranslationState::Stale);
        assert!(s.set_state("fr", TranslationState::InReview).is_err());
    }

    #[test]
    fn coverage_and_release_blockers() {
        let strings = vec![
            string("a", Some(TranslationState::Approved)),
            string("b", Some(TranslationState::InReview)),
            string("c", None),
            string("d", Some(TranslationState::Approved)),
        ];
        let cov = locale_coverage(&strings, "bn");
        assert_eq!(cov.total, 4);
        assert_eq!(cov.approved, 2);
        assert_eq!(cov.missing, 1);
        assert_eq!(cov.approved_fraction(), 0.5);
        assert!(!cov.complete());
        assert_eq!(
            release_blocking_locales(&strings, &["bn", "en"], 0.9),
            vec!["bn", "en"]
        );
        assert!(release_blocking_locales(&strings, &["bn"], 0.5).is_empty());
        assert_eq!(locale_coverage(&[], "bn").approved_fraction(), 1.0);
    }

    #[test]
    fn subtitle_locale_blockers() {
        let locales = vec![
            LocaleSubtitles {
                locale: "bn".into(),
                cue_count: 10,
                expected_cue_count: 10,
                qa_passed: true,
                font_covered: true,
            },
            LocaleSubtitles {
                locale: "ar".into(),
                cue_count: 7,
                expected_cue_count: 10,
                qa_passed: false,
                font_covered: false,
            },
        ];
        assert!(locales[0].ready());
        let blockers = subtitle_delivery_blockers(&locales);
        assert_eq!(blockers.len(), 3);
        assert!(blockers.iter().all(|b| b.starts_with("ar:")));
    }

    #[test]
    fn layout_planning_and_placeholders() {
        let de = layout_plan("de", 1.3, false);
        assert_eq!(de.width_factor, 1.3);
        assert_eq!(de.font_scale, 1.0);
        let extreme = layout_plan("x", 2.0, true);
        assert_eq!(extreme.width_factor, 1.4);
        assert!((extreme.font_scale - 0.75).abs() < 1e-9);
        assert!(extreme.rtl);
        assert_eq!(layout_plan("en", f64::NAN, false).width_factor, 1.0);

        assert_eq!(
            placeholders("Hi {name}, {count} new"),
            vec!["count", "name"]
        );
        assert!(placeholder_problems("Hi {name}", "{name}, হ্যালো").is_empty());
        assert_eq!(
            placeholder_problems("Hi {name} {count}", "Hi {name} {extra}"),
            vec!["missing placeholder {count}", "unknown placeholder {extra}"]
        );
        assert!(placeholders("no tokens {broken").is_empty());
    }
}
