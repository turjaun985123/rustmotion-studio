//! Plan 3 domain D08 (RM-5351..5400) — lip-sync and visemes pack.
//!
//! Pure logic: phoneme -> viseme mapping for English and Bangla,
//! Bangla grapheme segmentation (conjuncts via virama U+09CD stay
//! one unit), subtitle-cue timing to a viseme track, coarticulation
//! smoothing, and jaw/mouth channel derivation. Audio analysis
//! itself stays outside; callers pass cues or phoneme timings.

use serde::{Deserialize, Serialize};

/// Mouth shapes. Names follow common viseme sets; `Rest` is the
/// neutral/silence shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Viseme {
    Rest,
    /// Bilabial closure: p, b, m / প ব ম
    Bilabial,
    /// Labiodental: f, v
    Labiodental,
    /// Dental: th / থ ধ (aspirated dentals approximate here)
    Dental,
    /// Alveolar: t, d, n, l / ত দ ন ল
    Alveolar,
    /// Velar: k, g / ক গ
    Velar,
    /// Sibilant: s, z, sh / স শ ষ
    Sibilant,
    /// Affricate: ch, j / চ জ
    Affricate,
    /// Rounded vowel: u, o / উ ও
    Rounded,
    /// Open vowel: a / আ
    Open,
    /// Mid vowel: e / এ
    Mid,
    /// Spread vowel: i / ই
    Spread,
    /// R: r / র ড়
    Rhotic,
    /// W glide: w
    GlideW,
    /// Y glide: y / য়
    GlideY,
}

impl Viseme {
    /// (jaw_open, mouth_width, lip_round) targets in 0..1
    /// (width/round bipolar-ish: width 0.5 neutral).
    pub fn mouth_targets(&self) -> (f32, f32, f32) {
        match self {
            Viseme::Rest => (0.05, 0.5, 0.0),
            Viseme::Bilabial => (0.0, 0.5, 0.1),
            Viseme::Labiodental => (0.1, 0.55, 0.0),
            Viseme::Dental => (0.2, 0.55, 0.0),
            Viseme::Alveolar => (0.25, 0.55, 0.0),
            Viseme::Velar => (0.35, 0.5, 0.0),
            Viseme::Sibilant => (0.12, 0.65, 0.0),
            Viseme::Affricate => (0.2, 0.6, 0.2),
            Viseme::Rounded => (0.3, 0.3, 0.9),
            Viseme::Open => (0.85, 0.55, 0.0),
            Viseme::Mid => (0.45, 0.6, 0.0),
            Viseme::Spread => (0.25, 0.8, 0.0),
            Viseme::Rhotic => (0.3, 0.5, 0.3),
            Viseme::GlideW => (0.2, 0.3, 0.95),
            Viseme::GlideY => (0.2, 0.7, 0.0),
        }
    }
}

/// Map an English phoneme token (ARPABET-ish, lowercase) to viseme.
pub fn viseme_for_phoneme_en(phoneme: &str) -> Viseme {
    match phoneme.to_lowercase().as_str() {
        "p" | "b" | "m" => Viseme::Bilabial,
        "f" | "v" => Viseme::Labiodental,
        "th" | "dh" => Viseme::Dental,
        "t" | "d" | "n" | "l" => Viseme::Alveolar,
        "k" | "g" | "ng" => Viseme::Velar,
        "s" | "z" | "sh" | "zh" => Viseme::Sibilant,
        "ch" | "jh" | "j" => Viseme::Affricate,
        "uw" | "uh" | "ow" | "ao" | "u" | "o" => Viseme::Rounded,
        "aa" | "ae" | "a" => Viseme::Open,
        "eh" | "er" | "e" => Viseme::Mid,
        "iy" | "ih" | "i" => Viseme::Spread,
        "r" => Viseme::Rhotic,
        "w" => Viseme::GlideW,
        "y" => Viseme::GlideY,
        "hh" | "h" | "sil" | "" => Viseme::Rest,
        _ => Viseme::Mid,
    }
}

/// Map a Bangla base letter (single char, no matra) to a viseme.
/// Aspirated/voiced pairs share a mouth shape with their base.
pub fn viseme_for_bangla_letter(c: char) -> Option<Viseme> {
    Some(match c {
        'অ' | 'আ' => Viseme::Open,
        'ই' | 'ঈ' => Viseme::Spread,
        'উ' | 'ঊ' => Viseme::Rounded,
        'ঋ' => Viseme::Rhotic,
        'এ' | 'ঐ' => Viseme::Mid,
        'ও' | 'ঔ' => Viseme::Rounded,
        'ক' | 'খ' | 'গ' | 'ঘ' | 'ঙ' => Viseme::Velar,
        'চ' | 'ছ' | 'জ' | 'ঝ' | 'ঞ' => Viseme::Affricate,
        'ট' | 'ঠ' | 'ড' | 'ঢ' | 'ণ' => Viseme::Alveolar,
        'ত' | 'থ' | 'দ' | 'ধ' | 'ন' => Viseme::Dental,
        'প' | 'ফ' | 'ব' | 'ভ' | 'ম' => Viseme::Bilabial,
        'য' => Viseme::GlideY, // য় = য+় nukta, base char matches
        'র' => Viseme::Rhotic, // ড়/ঢ় = ড/ঢ+় nukta, base chars are Alveolar above
        'ল' => Viseme::Alveolar,
        'শ' | 'ষ' | 'স' => Viseme::Sibilant,
        'হ' => Viseme::Rest,
        _ => return None,
    })
}

/// Vowel sign (matra) -> viseme override for its consonant cluster.
pub fn viseme_for_bangla_matra(c: char) -> Option<Viseme> {
    Some(match c {
        'া' => Viseme::Open,
        'ি' | 'ী' => Viseme::Spread,
        'ু' | 'ূ' => Viseme::Rounded,
        'ৃ' => Viseme::Rhotic,
        'ে' | 'ৈ' => Viseme::Mid,
        'ো' | 'ৌ' => Viseme::Rounded,
        _ => return None,
    })
}

const VIRAMA: char = '\u{09cd}'; // ্

/// Segment Bangla text into grapheme-ish clusters: a base letter
/// plus following matras/signs, and virama joins the next consonant
/// into the same cluster (conjunct). Spaces/punctuation are their
/// own clusters. Deterministic, allocation-light.
pub fn segment_bangla(text: &str) -> Vec<String> {
    let mut clusters: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut join_next = false;
    for c in text.chars() {
        let is_combining = ('\u{09be}'..='\u{09cc}').contains(&c)
            || c == VIRAMA
            || c == '\u{0981}'
            || c == '\u{0982}'
            || c == '\u{0983}'
            || c == '\u{09bc}';
        if current.is_empty() {
            current.push(c);
        } else if is_combining || join_next {
            current.push(c);
        } else {
            clusters.push(std::mem::take(&mut current));
            current.push(c);
        }
        join_next = c == VIRAMA;
    }
    if !current.is_empty() {
        clusters.push(current);
    }
    clusters
}

/// Viseme sequence for Bangla text: each cluster contributes its
/// matra viseme if present, else its first base letter's viseme.
/// Whitespace/punctuation -> Rest.
pub fn visemes_for_bangla(text: &str) -> Vec<Viseme> {
    segment_bangla(text)
        .iter()
        .map(|cluster| {
            let mut base: Option<Viseme> = None;
            for c in cluster.chars() {
                if let Some(v) = viseme_for_bangla_matra(c) {
                    return v;
                }
                if base.is_none() {
                    base = viseme_for_bangla_letter(c);
                }
            }
            base.unwrap_or(Viseme::Rest)
        })
        .collect()
}

/// Crude English grapheme -> viseme sequence for subtitle-driven
/// lip-sync when no phoneme track exists. Digraphs first.
pub fn visemes_for_english(text: &str) -> Vec<Viseme> {
    let lower: Vec<char> = text.to_lowercase().chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lower.len() {
        let c = lower[i];
        if !c.is_alphabetic() {
            out.push(Viseme::Rest);
            i += 1;
            continue;
        }
        let pair: String = lower[i..].iter().take(2).collect();
        let (viseme, consumed) = match pair.as_str() {
            "sh" | "zh" => (Viseme::Sibilant, 2),
            "ch" => (Viseme::Affricate, 2),
            "th" => (Viseme::Dental, 2),
            "ng" => (Viseme::Velar, 2),
            "oo" | "ou" | "ow" => (Viseme::Rounded, 2),
            "ee" | "ea" => (Viseme::Spread, 2),
            _ => {
                let v = match c {
                    'p' | 'b' | 'm' => Viseme::Bilabial,
                    'f' | 'v' => Viseme::Labiodental,
                    't' | 'd' | 'n' | 'l' => Viseme::Alveolar,
                    'k' | 'g' | 'c' | 'q' | 'x' => Viseme::Velar,
                    's' | 'z' => Viseme::Sibilant,
                    'j' => Viseme::Affricate,
                    'a' => Viseme::Open,
                    'e' => Viseme::Mid,
                    'i' => Viseme::Spread,
                    'o' | 'u' => Viseme::Rounded,
                    'r' => Viseme::Rhotic,
                    'w' => Viseme::GlideW,
                    'y' => Viseme::GlideY,
                    _ => Viseme::Rest, // h and others
                };
                (v, 1)
            }
        };
        out.push(viseme);
        i += consumed;
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VisemeKey {
    pub time_s: f64,
    pub viseme: Viseme,
    /// Hold duration before blending to the next key.
    pub hold_s: f64,
}

/// Distribute a cue's visemes across its time span. Vowels get
/// more time than consonants (weight by jaw openness), Rest keys
/// bracket the cue so the mouth settles between lines.
pub fn cue_to_viseme_track(text: &str, start_s: f64, end_s: f64, bangla: bool) -> Vec<VisemeKey> {
    let visemes = if bangla {
        visemes_for_bangla(text)
    } else {
        visemes_for_english(text)
    };
    let spoken: Vec<Viseme> = visemes.into_iter().filter(|v| *v != Viseme::Rest).collect();
    let span = (end_s - start_s).max(0.0);
    if spoken.is_empty() || span <= 0.0 {
        return vec![VisemeKey {
            time_s: start_s,
            viseme: Viseme::Rest,
            hold_s: span,
        }];
    }
    let weights: Vec<f64> = spoken
        .iter()
        .map(|v| 0.6 + v.mouth_targets().0 as f64)
        .collect();
    let total: f64 = weights.iter().sum();
    let mut keys = Vec::with_capacity(spoken.len() + 2);
    keys.push(VisemeKey {
        time_s: start_s,
        viseme: Viseme::Rest,
        hold_s: 0.0,
    });
    let mut t = start_s;
    for (viseme, w) in spoken.iter().zip(weights.iter()) {
        let dur = span * w / total;
        keys.push(VisemeKey {
            time_s: t,
            viseme: *viseme,
            hold_s: dur,
        });
        t += dur;
    }
    keys.push(VisemeKey {
        time_s: end_s,
        viseme: Viseme::Rest,
        hold_s: 0.0,
    });
    keys
}

/// Sample mouth targets at a time with coarticulation: blend
/// between neighbouring keys over `blend_s` seconds centred on
/// each key boundary, so shapes anticipate and relax.
pub fn sample_mouth(keys: &[VisemeKey], time_s: f64, blend_s: f64) -> (f32, f32, f32) {
    if keys.is_empty() {
        return Viseme::Rest.mouth_targets();
    }
    if time_s <= keys[0].time_s {
        return keys[0].viseme.mouth_targets();
    }
    for pair in keys.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if time_s < b.time_s {
            let half = (blend_s / 2.0).max(0.0);
            let boundary = b.time_s;
            if time_s < boundary - half {
                return a.viseme.mouth_targets();
            }
            let t = if blend_s <= 0.0 {
                1.0
            } else {
                ((time_s - (boundary - half)) / blend_s).clamp(0.0, 1.0) as f32
            };
            let smooth = t * t * (3.0 - 2.0 * t);
            let (ja, wa, ra) = a.viseme.mouth_targets();
            let (jb, wb, rb) = b.viseme.mouth_targets();
            return (
                ja + (jb - ja) * smooth,
                wa + (wb - wa) * smooth,
                ra + (rb - ra) * smooth,
            );
        }
    }
    keys.last().unwrap().viseme.mouth_targets()
}

/// Detect Bangla script presence (U+0980..U+09FF) for routing a
/// subtitle cue to the Bangla viseme path.
pub fn contains_bangla(text: &str) -> bool {
    text.chars().any(|c| ('\u{0980}'..='\u{09ff}').contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bangla_letters_and_matras() {
        assert_eq!(viseme_for_bangla_letter('ম'), Some(Viseme::Bilabial));
        assert_eq!(viseme_for_bangla_letter('ক'), Some(Viseme::Velar));
        assert_eq!(viseme_for_bangla_matra('া'), Some(Viseme::Open));
        assert_eq!(viseme_for_bangla_matra('ু'), Some(Viseme::Rounded));
    }

    #[test]
    fn bangla_conjunct_stays_one_cluster() {
        // ক্ষ = ক + ্ + ষ ; "ক্ষমা" -> [ক্ষ, মা]
        let clusters = segment_bangla("ক্ষমা");
        assert_eq!(clusters.len(), 2, "{clusters:?}");
        assert_eq!(clusters[0], "ক্ষ");
        // মা carries া matra -> Open.
        let visemes = visemes_for_bangla("ক্ষমা");
        assert_eq!(visemes[1], Viseme::Open);
        // "আমি" -> আ (Open), মি (Spread via ি)
        assert_eq!(
            visemes_for_bangla("আমি"),
            vec![Viseme::Open, Viseme::Spread]
        );
    }

    #[test]
    fn english_digraphs() {
        let v = visemes_for_english("ship");
        assert_eq!(v[0], Viseme::Sibilant);
        assert_eq!(*v.last().unwrap(), Viseme::Bilabial);
        assert_eq!(viseme_for_phoneme_en("M"), Viseme::Bilabial);
        assert_eq!(viseme_for_phoneme_en("sil"), Viseme::Rest);
    }

    #[test]
    fn cue_track_brackets_and_covers_span() {
        let keys = cue_to_viseme_track("আমি ভালো আছি", 1.0, 3.0, true);
        assert_eq!(keys.first().unwrap().viseme, Viseme::Rest);
        assert_eq!(keys.last().unwrap().viseme, Viseme::Rest);
        assert_eq!(keys.last().unwrap().time_s, 3.0);
        // Times strictly non-decreasing.
        for w in keys.windows(2) {
            assert!(w[1].time_s >= w[0].time_s);
        }
        assert!(contains_bangla("আমি"));
        assert!(!contains_bangla("hello"));
    }

    #[test]
    fn sample_mouth_coarticulates() {
        let keys = vec![
            VisemeKey {
                time_s: 0.0,
                viseme: Viseme::Bilabial,
                hold_s: 0.5,
            },
            VisemeKey {
                time_s: 0.5,
                viseme: Viseme::Open,
                hold_s: 0.5,
            },
        ];
        let (jaw_closed, _, _) = sample_mouth(&keys, 0.1, 0.12);
        assert!(jaw_closed < 0.05);
        let (jaw_mid, _, _) = sample_mouth(&keys, 0.5, 0.12);
        assert!(jaw_mid > 0.3 && jaw_mid < 0.6);
        let (jaw_open, _, _) = sample_mouth(&keys, 0.9, 0.12);
        assert!(jaw_open > 0.8);
        assert_eq!(sample_mouth(&[], 0.0, 0.1), Viseme::Rest.mouth_targets());
    }
}
