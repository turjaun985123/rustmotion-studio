//! Wave 6 property/fuzz-ish tests: deterministic mutations of
//! valid project RON must never panic the parser or validator.
//! `Project::from_ron` returns `Ok`/`Err`; both are acceptable,
//! a panic (or hang) is not. No new dependencies: a seeded LCG
//! drives every mutation, so failures reproduce exactly.

use std::path::{Path, PathBuf};

use rm_core::Project;

/// SplitMix-style LCG: tiny, deterministic, good enough to
/// scatter mutation positions and bytes.
struct Lcg(u64);

impl Lcg {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    fn below(&mut self, bound: usize) -> usize {
        assert!(bound > 0);
        (self.next_u64() % bound as u64) as usize
    }
}

/// Bytes worth injecting: RON structure, digits, float syntax,
/// string/comment markers and plain letters.
const INJECT: &[u8] = b"()[]{}:,.'\"0123456789.eE+-_truefalsnSomeN\x00\xff";

fn mutate(rng: &mut Lcg, original: &[u8]) -> Vec<u8> {
    let mut bytes = original.to_vec();
    // One case in eight is a pure truncation at a random point.
    if rng.below(8) == 0 {
        let cut = rng.below(bytes.len() + 1);
        bytes.truncate(cut);
        return bytes;
    }
    let mutations = 1 + rng.below(5);
    for _ in 0..mutations {
        if bytes.is_empty() {
            break;
        }
        match rng.below(4) {
            // Byte flip to an injected byte.
            0 => {
                let pos = rng.below(bytes.len());
                bytes[pos] = INJECT[rng.below(INJECT.len())];
            }
            // Insertion.
            1 => {
                let pos = rng.below(bytes.len() + 1);
                bytes.insert(pos, INJECT[rng.below(INJECT.len())]);
            }
            // Deletion.
            2 => {
                let pos = rng.below(bytes.len());
                bytes.remove(pos);
            }
            // Digit scramble: keeps numbers numeric but changes
            // magnitudes (frame counts, sizes, gains).
            _ => {
                let pos = rng.below(bytes.len());
                if bytes[pos].is_ascii_digit() {
                    bytes[pos] = b'0' + rng.below(10) as u8;
                } else {
                    bytes[pos] = INJECT[rng.below(INJECT.len())];
                }
            }
        }
    }
    bytes
}

fn example_ron(name: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../projects/examples")
        .join(name)
        .join("project.ron");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

#[test]
fn mutated_project_ron_never_panics_parser_or_validator() {
    // v1, v3 (with non-ASCII dialogue text) and v4 multi-scene.
    let examples = ["spinning-cube", "fox-dialogue", "three-scene-story"];
    let cases_per_example = 2_000usize;
    let mut rng = Lcg(0x5eed_0111_0576);
    let mut parsed_ok = 0usize;
    let mut parsed_err = 0usize;
    for name in examples {
        let original = example_ron(name);
        // Sanity: the unmutated example parses and validates.
        Project::from_ron(&original)
            .unwrap_or_else(|e| panic!("example {name} must parse cleanly: {e}"));
        for _case in 0..cases_per_example {
            let mutated = mutate(&mut rng, original.as_bytes());
            // A real file with invalid UTF-8 fails at read time;
            // lossy conversion keeps the parser itself under test
            // for the byte patterns that survive as text.
            let text = String::from_utf8_lossy(&mutated);
            match Project::from_ron(&text) {
                Ok(project) => {
                    parsed_ok += 1;
                    // from_ron already validated; validate again
                    // and round-trip serialization must also be
                    // panic-free on mutated-but-accepted models.
                    let _ = project.validate();
                    if let Ok(round_trip) = project.to_ron() {
                        let _ = Project::from_ron(&round_trip);
                    }
                }
                Err(_) => parsed_err += 1,
            }
        }
    }
    assert_eq!(
        parsed_ok + parsed_err,
        examples.len() * cases_per_example,
        "every mutated case must produce Ok or Err, never a panic"
    );
    // Informational only (visible with --nocapture): the split
    // shows mutations are neither trivially all-accepted nor
    // all-rejected.
    println!("mutated RON: {parsed_ok} parsed ok, {parsed_err} rejected, 0 panics");
}
