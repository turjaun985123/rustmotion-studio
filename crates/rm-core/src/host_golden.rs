//! Phase D: golden/proof instantiation per domain (D23/D48/D49
//! execution leg, domains A-H).
//!
//! `proof_golden` is the judge and `proof-golden-fixtures.md`
//! the spec table; this module instantiates both as data:
//! the three live committed frame goldens (exactly the values
//! in `tests/golden/stats.json`, llvmpipe-measured) plus one
//! fixture spec per domain naming its producer, tolerance
//! class and evidence state. Specs whose producer has not run
//! are `SpecOnly` — present so coverage accounting is honest,
//! never counted as a passing golden. Statistics/hashes only;
//! no PNG is ever a fixture (repo law).

use crate::proof_golden::{
    judge_audio, judge_frame, judge_text, AudioGolden, FrameStats,
    FrameTolerances, GoldenFrame, GoldenVerdict,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProofDomain {
    Agent,
    Script,
    Render,
    RigAnimSim,
    Editor,
    Web,
    Pipeline,
    Trust,
}

impl ProofDomain {
    pub const ALL: [ProofDomain; 8] = [
        ProofDomain::Agent,
        ProofDomain::Script,
        ProofDomain::Render,
        ProofDomain::RigAnimSim,
        ProofDomain::Editor,
        ProofDomain::Web,
        ProofDomain::Pipeline,
        ProofDomain::Trust,
    ];

    pub fn code(self) -> char {
        match self {
            ProofDomain::Agent => 'A',
            ProofDomain::Script => 'B',
            ProofDomain::Render => 'C',
            ProofDomain::RigAnimSim => 'D',
            ProofDomain::Editor => 'E',
            ProofDomain::Web => 'F',
            ProofDomain::Pipeline => 'G',
            ProofDomain::Trust => 'H',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenKind {
    FrameStats,
    AudioStats,
    Text,
    Hash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceState {
    /// Committed values exist and CI judges them today.
    Live,
    /// Spec + producer named; fixture not yet produced.
    SpecOnly,
    /// Producer exists but needs human/hardware verdict.
    AwaitingVerdict,
}

/// One instantiated fixture spec. `producer` is the exact
/// command/step that creates the measured side; a spec
/// without one is invalid, not aspirational.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldenFixtureSpec {
    pub id: &'static str,
    pub domain: ProofDomain,
    pub kind: GoldenKind,
    pub producer: &'static str,
    pub state: EvidenceState,
    /// Why this tolerance: encoder noise, exact, loudness.
    pub tolerance_note: &'static str,
}

/// The live committed goldens, byte-for-byte the values in
/// `tests/golden/stats.json` (CI llvmpipe renders, run
/// 48968718212 artifacts). Duplicated as typed data so the
/// judge path is unit-tested; the JSON remains the CI input
/// until the integrator switches the step to this judge.
pub fn live_frame_goldens() -> Vec<GoldenFrame> {
    vec![
        GoldenFrame {
            id: "spinning-cube/frame_000015".to_string(),
            width: 640,
            height: 360,
            mean_rgb: [77.413, 86.376, 87.099],
            stddev_rgb: [41.778, 33.323, 18.864],
            block_hash: "0000107effffffff".to_string(),
        },
        GoldenFrame {
            id: "character-walk/frame_000050".to_string(),
            width: 640,
            height: 360,
            mean_rgb: [81.337, 97.333, 80.449],
            stddev_rgb: [28.508, 21.217, 11.931],
            block_hash: "0000fffff7ffffff".to_string(),
        },
        GoldenFrame {
            id: "fox-dialogue/frame_000150".to_string(),
            width: 640,
            height: 360,
            mean_rgb: [67.074, 79.238, 69.164],
            stddev_rgb: [50.362, 49.415, 42.271],
            block_hash: "0000ffffc7078181".to_string(),
        },
    ]
}

/// Per-domain fixture specs instantiated from
/// `proof-golden-fixtures.md`. Render rows for the live
/// frames are Live; everything else is honestly SpecOnly or
/// AwaitingVerdict until its producer run is committed.
pub fn domain_fixture_specs() -> Vec<GoldenFixtureSpec> {
    use EvidenceState::{AwaitingVerdict, Live, SpecOnly};
    use GoldenKind::{AudioStats, FrameStats, Hash, Text};
    use ProofDomain::{Agent, Editor, Pipeline, Render, RigAnimSim, Script, Trust, Web};
    let spec = |id, domain, kind, producer, state, tolerance_note| GoldenFixtureSpec {
        id,
        domain,
        kind,
        producer,
        state,
        tolerance_note,
    };
    vec![
        spec(
            "agent/routing-trace",
            Agent,
            Text,
            "agent eval harness, fixed prompts, normalized JSON",
            SpecOnly,
            "exact text; tool-call order is the contract",
        ),
        spec(
            "script/fox-story-edit-hash",
            Script,
            Hash,
            "rustmotion script run --dry-run (fox-story.rms)",
            SpecOnly,
            "exact hash; VM and interpreter must agree",
        ),
        spec(
            "script/diagnostic-spans",
            Script,
            Text,
            "script check on the differential corpus",
            SpecOnly,
            "exact spans; wording may drift only by update rule",
        ),
        spec(
            "spinning-cube/frame_000015",
            Render,
            FrameStats,
            "llvmpipe render + rustmotion frame-stats",
            Live,
            "mean/stddev 3.0, block-hash hamming 10 (stats.json)",
        ),
        spec(
            "character-walk/frame_000050",
            Render,
            FrameStats,
            "llvmpipe render + rustmotion frame-stats",
            Live,
            "mean/stddev 3.0, block-hash hamming 10 (stats.json)",
        ),
        spec(
            "fox-dialogue/frame_000150",
            Render,
            FrameStats,
            "llvmpipe render + rustmotion frame-stats",
            Live,
            "mean/stddev 3.0, block-hash hamming 10 (stats.json)",
        ),
        spec(
            "render/material-matrix",
            Render,
            FrameStats,
            "material-studio showcase stills + frame-stats",
            SpecOnly,
            "default frame tolerances per material cell",
        ),
        spec(
            "render/shadow-scenes",
            Render,
            FrameStats,
            "shadow showcase stills + frame-stats",
            AwaitingVerdict,
            "default tolerances; real-GPU look is the user's call",
        ),
        spec(
            "rig/pose-hash",
            RigAnimSim,
            Hash,
            "evaluate/bake commands at named frames",
            SpecOnly,
            "exact pose hash; retarget keeps its own row",
        ),
        spec(
            "sim/replay-hash",
            RigAnimSim,
            Hash,
            "sim replay from recorded seed",
            SpecOnly,
            "exact hash; determinism is the fixture",
        ),
        spec(
            "editor/default-tab-screenshot",
            Editor,
            FrameStats,
            "headless editor screenshot step + frame-stats",
            AwaitingVerdict,
            "stats only; Bangla text presence checked separately",
        ),
        spec(
            "web/webgl2-tier-frame",
            Web,
            FrameStats,
            "headless Chrome WebGL2 proof + frame-stats",
            SpecOnly,
            "default tolerances; WebGPU never claimed from SwiftShader",
        ),
        spec(
            "pipeline/migration-frame",
            Pipeline,
            FrameStats,
            "migration export still + frame-stats",
            SpecOnly,
            "default tolerances",
        ),
        spec(
            "pipeline/loudness",
            Pipeline,
            AudioStats,
            "export/finish step + ffprobe loudnorm measure",
            SpecOnly,
            "-14 LUFS target, true-peak ceiling per AudioGolden",
        ),
        spec(
            "pipeline/subtitle-text",
            Pipeline,
            Text,
            "export subtitle SRT/VTT, normalized lines",
            SpecOnly,
            "zero changed lines unless timing intentionally moves",
        ),
        spec(
            "trust/sbom-floor",
            Trust,
            Text,
            "SBOM generation, component-count floor line",
            SpecOnly,
            "floor, not exact: dependencies may only grow by review",
        ),
        spec(
            "trust/error-registry",
            Trust,
            Text,
            "error-code registry snapshot",
            SpecOnly,
            "exact; codes are a public contract",
        ),
    ]
}

/// Validate the instantiated spec table: unique ids, every
/// domain covered, producer + tolerance named, Live rows only
/// where a committed golden actually exists.
pub fn validate_fixture_specs(specs: &[GoldenFixtureSpec]) -> Vec<String> {
    let mut problems = Vec::new();
    let live_ids: Vec<String> = live_frame_goldens().into_iter().map(|g| g.id).collect();
    let mut seen: Vec<&str> = Vec::new();
    for spec in specs {
        if seen.contains(&spec.id) {
            problems.push(format!("duplicate fixture id {}", spec.id));
        }
        seen.push(spec.id);
        if spec.producer.trim().is_empty() {
            problems.push(format!("{}: no producer named", spec.id));
        }
        if spec.tolerance_note.trim().is_empty() {
            problems.push(format!("{}: no tolerance note", spec.id));
        }
        if spec.id.ends_with(".png") {
            problems.push(format!("{}: PNGs are never fixtures", spec.id));
        }
        if spec.state == EvidenceState::Live && !live_ids.iter().any(|id| id == spec.id) {
            problems.push(format!(
                "{}: marked Live but no committed golden exists",
                spec.id
            ));
        }
    }
    for domain in ProofDomain::ALL {
        if !specs.iter().any(|spec| spec.domain == domain) {
            problems.push(format!("domain {} has no fixture spec", domain.code()));
        }
    }
    problems.sort();
    problems
}

/// Coverage accounting that cannot inflate: counts by state,
/// per domain. SpecOnly/AwaitingVerdict are reported, never
/// folded into Live.
pub fn coverage_by_domain(specs: &[GoldenFixtureSpec]) -> BTreeMap<char, (usize, usize, usize)> {
    let mut coverage: BTreeMap<char, (usize, usize, usize)> = BTreeMap::new();
    for domain in ProofDomain::ALL {
        coverage.insert(domain.code(), (0, 0, 0));
    }
    for spec in specs {
        let entry = coverage.entry(spec.domain.code()).or_insert((0, 0, 0));
        match spec.state {
            EvidenceState::Live => entry.0 += 1,
            EvidenceState::SpecOnly => entry.1 += 1,
            EvidenceState::AwaitingVerdict => entry.2 += 1,
        }
    }
    coverage
}

/// Judge a measured frame against a live golden by id.
/// Unknown id is Invalid (fixture defect), not Fail.
pub fn judge_live_frame(id: &str, measured: &FrameStats) -> GoldenVerdict {
    let goldens = live_frame_goldens();
    let Some(golden) = goldens.iter().find(|golden| golden.id == id) else {
        return GoldenVerdict::Invalid(vec![format!("no live golden with id {id}")]);
    };
    judge_frame(golden, measured, &FrameTolerances::default())
}

/// The pipeline loudness golden as data (-14 LUFS target from
/// the Wave 3 loudnorm proof; tolerance absorbs encoder
/// variance, ceiling is the delivery limit).
pub fn loudness_golden() -> AudioGolden {
    AudioGolden {
        integrated_lufs: -14.0,
        true_peak_dbtp: -1.0,
        lufs_tolerance: 0.5,
        peak_ceiling_dbtp: -1.0,
    }
}

pub fn judge_loudness(got_lufs: f64, got_peak_dbtp: f64) -> GoldenVerdict {
    judge_audio(&loudness_golden(), got_lufs, got_peak_dbtp)
}

/// Text golden dispatch with the spec's zero-drift default.
pub fn judge_text_fixture(golden: &str, got: &str) -> GoldenVerdict {
    judge_text(golden, got, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proof_golden::validate_golden_set;

    fn measured_like(golden: &GoldenFrame) -> FrameStats {
        FrameStats {
            width: golden.width,
            height: golden.height,
            mean_rgb: golden.mean_rgb,
            stddev_rgb: golden.stddev_rgb,
            block_hash: u64::from_str_radix(&golden.block_hash, 16).unwrap(),
        }
    }

    #[test]
    fn live_goldens_validate_as_a_set() {
        let goldens = live_frame_goldens();
        assert_eq!(goldens.len(), 3);
        assert!(validate_golden_set(&goldens).is_empty());
    }

    #[test]
    fn live_frame_judges_pass_and_drift_fails() {
        let golden = &live_frame_goldens()[0];
        assert!(judge_live_frame(&golden.id, &measured_like(golden)).is_pass());
        let mut drifted = measured_like(golden);
        drifted.mean_rgb[0] += 20.0;
        assert!(matches!(
            judge_live_frame(&golden.id, &drifted),
            GoldenVerdict::Fail(_)
        ));
        assert!(matches!(
            judge_live_frame("nope/frame_000001", &drifted),
            GoldenVerdict::Invalid(_)
        ));
    }

    #[test]
    fn spec_table_is_valid_and_covers_all_domains() {
        let specs = domain_fixture_specs();
        assert!(validate_fixture_specs(&specs).is_empty());
        let coverage = coverage_by_domain(&specs);
        assert_eq!(coverage.len(), 8);
        // Only the three committed render frames are Live.
        let live: usize = coverage.values().map(|counts| counts.0).sum();
        assert_eq!(live, 3);
        assert_eq!(coverage[&'C'].0, 3);
    }

    #[test]
    fn fake_live_and_png_specs_are_rejected() {
        let mut specs = domain_fixture_specs();
        specs.push(GoldenFixtureSpec {
            id: "render/invented.png",
            domain: ProofDomain::Render,
            kind: GoldenKind::FrameStats,
            producer: "nowhere",
            state: EvidenceState::Live,
            tolerance_note: "none",
        });
        let problems = validate_fixture_specs(&specs);
        assert!(problems.iter().any(|p| p.contains("PNG")));
        assert!(problems.iter().any(|p| p.contains("marked Live")));
    }

    #[test]
    fn loudness_golden_judges() {
        assert!(judge_loudness(-14.2, -1.5).is_pass());
        assert!(matches!(
            judge_loudness(-20.0, -1.5),
            GoldenVerdict::Fail(_)
        ));
        assert!(matches!(
            judge_loudness(-14.0, -0.2),
            GoldenVerdict::Fail(_)
        ));
    }

    #[test]
    fn text_fixture_zero_drift() {
        assert!(judge_text_fixture("a\nb\n", "a\nb\n").is_pass());
        assert!(matches!(
            judge_text_fixture("a\nb\n", "a\nc\n"),
            GoldenVerdict::Fail(_)
        ));
    }
}
